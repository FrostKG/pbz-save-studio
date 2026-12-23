use aes::cipher::{generic_array::GenericArray, BlockDecrypt, KeyInit};
use anyhow::{bail, Result};

/// Archive key of the shipped game, as published in PBZ-Editor's source.
const PAK_KEY: [u8; 32] = [
    0x4B, 0xC8, 0xA5, 0x1E, 0x53, 0x81, 0x32, 0x50, 0x73, 0xF2, 0xBC, 0x7D, 0x4E, 0x30, 0x89, 0xCD,
    0x55, 0x7C, 0x4E, 0x9B, 0x7D, 0x45, 0x39, 0x01, 0xC2, 0xC7, 0x95, 0x51, 0x88, 0x67, 0xE0, 0x1D,
];

pub fn decrypt(data: &mut [u8]) -> Result<()> {
    if data.len() % 16 != 0 {
        bail!("AES block alignment");
    }
    let cipher = aes::Aes256::new(GenericArray::from_slice(&PAK_KEY));
    for block in data.chunks_exact_mut(16) {
        cipher.decrypt_block(GenericArray::from_mut_slice(block));
    }
    Ok(())
}

pub struct Reader<'a> {
    pub data: &'a [u8],
    pub pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    pub fn at(data: &'a [u8], pos: usize) -> Self {
        Self { data, pos }
    }
    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        match self.pos.checked_add(n) {
            Some(end) if end <= self.data.len() => {
                let out = &self.data[self.pos..end];
                self.pos = end;
                Ok(out)
            }
            _ => bail!("truncated resource"),
        }
    }
    pub fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?))
    }
    pub fn i32(&mut self) -> Result<i32> {
        Ok(self.u32()? as i32)
    }
    pub fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into()?))
    }
    pub fn fstring(&mut self) -> Result<String> {
        let n = self.i32()?;
        let len = n.unsigned_abs() as usize;
        if len > 16_000_000 {
            bail!("invalid string length");
        }
        let text = if n < 0 {
            utf16(self.take(len * 2)?)?
        } else {
            String::from_utf8(self.take(len)?.to_vec())?
        };
        Ok(text.trim_end_matches('\0').to_owned())
    }
}

pub fn utf16(raw: &[u8]) -> Result<String> {
    let units: Vec<u16> = raw.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    Ok(String::from_utf16(&units)?)
}
