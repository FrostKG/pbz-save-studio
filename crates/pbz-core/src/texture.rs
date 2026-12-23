//! Turns a cooked UE 5.6 UI texture into a small PNG for the item lists.
use crate::reader::Reader;
use anyhow::{anyhow, bail, Context, Result};
use base64::Engine;
use memchr::memmem;

const MAX_SIDE: u32 = 8192;

/// Width, height and RGBA pixels of the texture's only (top) mip stored in the package.
pub fn decode(package: &[u8]) -> Result<(u32, u32, Vec<u8>)> {
    // Layout: width, height, depth flags, "PF_xxx", first mip, mip count, data index, pixels, width, height, 1.
    let at = memmem::rfind_iter(package, b"PF_").next().context("not a texture")?;
    let head = at.checked_sub(16).context("texture header")?;
    let mut r = Reader::at(package, head);
    let (width, height, _) = (r.u32()?, r.u32()?, r.u32()?);
    let format = r.fstring()?;
    if width == 0 || height == 0 || width > MAX_SIDE || height > MAX_SIDE { bail!("texture size {width}x{height}"); }
    let (w, h) = (width as usize, height as usize);
    let blocks = w.div_ceil(4) * h.div_ceil(4);
    let size = match format.as_str() {
        "PF_DXT1" => blocks * 8,
        "PF_DXT5" | "PF_BC7" => blocks * 16,
        "PF_B8G8R8A8" => w * h * 4,
        other => bail!("unsupported texture format {other}"),
    };
    r.take(12)?;
    let data = r.take(size)?;
    if (r.u32()?, r.u32()?) != (width, height) { bail!("pixels are not stored in the package"); }
    let mut pixels = vec![0u32; w * h];
    match format.as_str() {
        "PF_DXT1" => texture2ddecoder::decode_bc1(data, w, h, &mut pixels),
        "PF_DXT5" => texture2ddecoder::decode_bc3(data, w, h, &mut pixels),
        "PF_BC7" => texture2ddecoder::decode_bc7(data, w, h, &mut pixels),
        _ => { for (p, c) in pixels.iter_mut().zip(data.chunks_exact(4)) { *p = u32::from_le_bytes([c[0], c[1], c[2], c[3]]); } Ok(()) }
    }.map_err(|e| anyhow!("texture decode: {e}"))?;
    // The decoder returns BGRA words.
    let rgba = pixels.iter().flat_map(|p| { let [b, g, r, a] = p.to_le_bytes(); [r, g, b, a] }).collect();
    Ok((width, height, rgba))
}

/// Cuts the transparent margin, which is most of the picture for many items.
fn trim(width: u32, height: u32, rgba: Vec<u8>) -> (u32, u32, Vec<u8>) {
    let w = width as usize;
    let (mut left, mut top, mut right, mut bottom) = (w, height as usize, 0, 0);
    for (i, p) in rgba.chunks_exact(4).enumerate() {
        // Faint haze around glows does not count.
        if p[3] > 24 {
            let (x, y) = (i % w, i / w);
            (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x + 1), bottom.max(y + 1));
        }
    }
    if right == 0 { return (width, height, rgba); }
    let cut = (top..bottom).flat_map(|y| rgba[(y * w + left) * 4..(y * w + right) * 4].iter().copied()).collect();
    ((right - left) as u32, (bottom - top) as u32, cut)
}

/// Averages blocks of pixels, weighting colour by opacity so edges stay clean.
fn shrink(width: u32, height: u32, rgba: &[u8], side: u32) -> (u32, u32, Vec<u8>) {
    let step = width.max(height).div_ceil(side).max(1) as usize;
    let (w, h) = (width as usize, height as usize);
    let (sw, sh) = (w.div_ceil(step), h.div_ceil(step));
    let mut out = Vec::with_capacity(sw * sh * 4);
    for y in 0..sh {
        for x in 0..sw {
            let (mut sum, mut alpha, mut count) = ([0u64; 3], 0u64, 0u64);
            for yy in y * step..((y + 1) * step).min(h) {
                for xx in x * step..((x + 1) * step).min(w) {
                    let p = &rgba[(yy * w + xx) * 4..][..4];
                    for c in 0..3 { sum[c] += p[c] as u64 * p[3] as u64; }
                    alpha += p[3] as u64;
                    count += 1;
                }
            }
            out.extend(sum.map(|v| v.checked_div(alpha).unwrap_or(0) as u8));
            out.push((alpha / count) as u8);
        }
    }
    (sw as u32, sh as u32, out)
}

/// Whether the item runs off the left side of the picture, as long weapons do.
/// A whole item only touches the side with a few pixels.
fn runs_off(width: u32, height: u32, rgba: &[u8]) -> bool {
    let solid = rgba.chunks_exact(4).step_by(width as usize).filter(|p| p[3] > 128).count();
    solid * 16 > height as usize
}

/// `data:` URL of a PNG no larger than `side` pixels on its longer edge.
pub fn thumbnail(package: &[u8], side: u32) -> Result<String> {
    let (width, height, rgba) = decode(package)?;
    let (width, height, rgba) = trim(width, height, rgba);
    let edge = if runs_off(width, height, &rgba) { ";edge=left" } else { "" };
    let (width, height, rgba) = shrink(width, height, &rgba, side);
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&rgba)?;
    Ok(format!("data:image/png{edge};base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(width: u32, pixels: &[u8]) -> Vec<u8> {
        let mut p = vec![0; 40];
        for v in [width, width, 1, 12] { p.extend(v.to_le_bytes()); }
        p.extend(b"PF_B8G8R8A8\0");
        p.extend([0; 12]);
        p.extend(pixels);
        for v in [width, width, 1] { p.extend(v.to_le_bytes()); }
        p
    }

    #[test]
    fn cuts_the_empty_margin() {
        let mut rgba = vec![0; 4 * 4 * 4];
        rgba[(4 + 2) * 4..][..4].copy_from_slice(&[9, 8, 7, 255]);
        assert_eq!(trim(4, 4, rgba), (1, 1, vec![9, 8, 7, 255]));
        assert_eq!(trim(1, 1, vec![0; 4]), (1, 1, vec![0; 4]));
    }

    #[test]
    fn notices_items_that_run_off_the_side() {
        let mut rgba = vec![0; 32 * 32 * 4];
        rgba[3] = 255;
        assert!(!runs_off(32, 32, &rgba));
        for y in 0..4 { rgba[y * 32 * 4 + 3] = 255; }
        assert!(runs_off(32, 32, &rgba));
    }

    #[test]
    fn reads_and_shrinks_pixels() {
        let blue_opaque_and_clear: Vec<u8> = [[255, 0, 0, 255], [0, 0, 0, 0], [255, 0, 0, 255], [0, 0, 0, 0]].concat();
        let (w, h, rgba) = decode(&package(2, &blue_opaque_and_clear)).unwrap();
        assert_eq!((w, h, &rgba[..4]), (2, 2, &[0, 0, 255, 255][..]));
        assert_eq!(shrink(w, h, &rgba, 1), (1, 1, vec![0, 0, 255, 127]));
        assert!(decode(&package(2, &blue_opaque_and_clear[..8])).is_err());
        assert!(thumbnail(&package(2, &blue_opaque_and_clear), 96).unwrap().starts_with("data:image/png;edge=left;base64,"));
    }
}
