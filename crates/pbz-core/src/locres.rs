use crate::reader::Reader;
use anyhow::{bail, Result};
use std::collections::HashMap;

const MAGIC: [u8; 16] = [0x0e, 0x14, 0x74, 0x75, 0x67, 0x4a, 0x03, 0xfc, 0x4a, 0x15, 0x90, 0x9d, 0xc3, 0x37, 0x7f, 0x1b];

/// Text by localization key, for one language.
pub fn parse(data: &[u8]) -> Result<HashMap<String, String>> {
    let mut r = Reader::new(data);
    if r.take(16)? != MAGIC || r.take(1)? != [3] {
        bail!("unsupported localization file");
    }
    let strings = r.u64()? as usize;
    r.u32()?;
    let mut keys = Vec::new();
    for _ in 0..r.u32()? {
        r.u32()?;
        r.fstring()?;
        for _ in 0..r.u32()? {
            r.u32()?;
            let key = r.fstring()?;
            r.u32()?;
            keys.push((key, r.u32()? as usize));
        }
    }
    let mut r = Reader::at(data, strings);
    let mut text = Vec::new();
    for _ in 0..r.u32()? {
        text.push(r.fstring()?);
        r.u32()?;
    }
    Ok(keys.into_iter().filter_map(|(k, i)| text.get(i).map(|t| (k, t.clone()))).collect())
}
