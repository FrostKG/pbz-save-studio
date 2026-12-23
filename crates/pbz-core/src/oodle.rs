use anyhow::{anyhow, Result};

const BLOCK: usize = 0x40000;

pub fn decompress(data: &[u8], size: usize) -> Result<Vec<u8>> {
    let mut out = vec![0; size];
    let n = oozextract::Extractor::new()
        .read_from_slice(data, &mut out)
        .map_err(|e| anyhow!("Oodle: {e:?}"))?;
    if n != size {
        return Err(anyhow!("Oodle: size mismatch {n} != {size}"));
    }
    Ok(out)
}

/// Valid Oodle stream made of uncompressed blocks. The game reads it as is.
pub fn store(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() + 2 * (data.len() / BLOCK + 1));
    for block in data.chunks(BLOCK) {
        out.extend_from_slice(&[0xCC, 0x06]);
        out.extend_from_slice(block);
    }
    out
}
