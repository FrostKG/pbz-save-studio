//! PBZS v3 save container: AES-GCM sealed, Oodle-packed JSON slots.
use crate::{oodle, reader::Reader};
use aes_gcm::{aead::{Aead, AeadCore, KeyInit, OsRng}, Aes256Gcm, Key, Nonce};
use anyhow::{anyhow, bail, Context, Result};
use memchr::memmem;
use serde_json::Value;
use std::{fs::File, path::Path};

const BLOCK_HEAD: [u8; 8] = *b"PBZS\x01\x01\0\0";
const ANCHOR: &str = "sealed but block is PLAINTEXT\0";

#[derive(Clone)]
pub struct SaveKey(Key<Aes256Gcm>);

impl SaveKey {
    /// Finds the key in the user's own game executable and proves it on `save`.
    pub fn from_exe(exe: &Path, save: &[u8]) -> Result<Self> {
        let file = File::open(exe).with_context(|| exe.display().to_string())?;
        // SAFETY: the map is read-only and dropped before this function returns.
        let map = unsafe { memmap2::Mmap::map(&file)? };
        let anchor: Vec<u8> = ANCHOR.encode_utf16().flat_map(u16::to_le_bytes).collect();
        let sealed = directory(save)?;
        for at in memmem::find_iter(&map, &anchor) {
            for pad in 0..16 {
                let at = at + anchor.len() + pad;
                let Some(raw) = map.get(at..at + 64) else { break };
                let key: Vec<u8> = raw[..32].iter().zip(&raw[32..]).map(|(a, b)| a ^ b).collect();
                let key = Self(*Key::<Aes256Gcm>::from_slice(&key));
                if key.open(sealed).is_ok() { return Ok(key); }
            }
        }
        bail!("no save key found in the game executable; the game version may be unsupported")
    }

    fn open(&self, block: &[u8]) -> Result<Vec<u8>> {
        if block.len() < 36 || block[..8] != BLOCK_HEAD { bail!("unknown sealed block"); }
        let mut body = block[36..].to_vec();
        body.extend_from_slice(&block[20..36]);
        Aes256Gcm::new(&self.0).decrypt(Nonce::from_slice(&block[8..20]), body.as_slice())
            .map_err(|_| anyhow!("save data is damaged or uses another key"))
    }

    fn seal(&self, plain: &[u8]) -> Result<Vec<u8>> {
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
        let body = Aes256Gcm::new(&self.0).encrypt(&nonce, plain).map_err(|_| anyhow!("encryption failed"))?;
        let (text, tag) = body.split_at(body.len() - 16);
        Ok([&BLOCK_HEAD[..], nonce.as_slice(), tag, text].concat())
    }
}

fn directory(save: &[u8]) -> Result<&[u8]> {
    if save.get(..4) != Some(b"PBZS") { bail!("not a Phantom Blade Zero save"); }
    let n = Reader::at(save, 8).u32()? as usize;
    Reader::at(save, 12).take(n)
}

pub struct Slot { pub name: String, method: u8, flags: u8, size: u32, block: Vec<u8> }

pub struct Save { head: [u8; 8], pub slots: Vec<Slot> }

impl Save {
    pub fn parse(data: &[u8], key: &SaveKey) -> Result<Self> {
        let sealed = directory(data)?;
        let dir = key.open(sealed)?;
        if dir.get(..12) != Some(&data[..12]) { bail!("save directory does not match its header"); }
        let base = 12 + sealed.len();
        let (mut r, mut next) = (Reader::at(&dir, 12), 0);
        let mut slots = Vec::new();
        for _ in 0..u16::from_le_bytes([data[6], data[7]]) {
            let n = r.take(2)?;
            let n = u16::from_le_bytes([n[0], n[1]]) as usize;
            let name = String::from_utf8(r.take(n)?.to_vec())?;
            let mf = r.take(2)?;
            let (size, off, len) = (r.u32()?, r.u32()? as usize, r.u32()? as usize);
            if off != next { bail!("unexpected slot layout"); }
            next = off + len;
            slots.push(Slot { name, method: mf[0], flags: mf[1], size, block: Reader::at(data, base + off).take(len)?.to_vec() });
        }
        if r.pos != dir.len() || base + next != data.len() { bail!("unexpected data after the last slot"); }
        Ok(Self { head: data[..8].try_into()?, slots })
    }

    pub fn write(&self, key: &SaveKey) -> Result<Vec<u8>> {
        let (mut rows, mut body): (Vec<u8>, Vec<u8>) = Default::default();
        for s in &self.slots {
            rows.extend((s.name.len() as u16).to_le_bytes());
            rows.extend(s.name.as_bytes());
            rows.extend([s.method, s.flags]);
            for n in [s.size, body.len() as u32, s.block.len() as u32] { rows.extend(n.to_le_bytes()); }
            body.extend(&s.block);
        }
        let mut out = self.head.to_vec();
        out.extend(((12 + rows.len() + 36) as u32).to_le_bytes());
        let dir = key.seal(&[&out[..], &rows].concat())?;
        out.extend(dir);
        out.extend(body);
        Ok(out)
    }

    pub fn text(&self, ix: usize, key: &SaveKey) -> Result<String> {
        let s = self.slots.get(ix).context("no such slot")?;
        let packed = key.open(&s.block)?;
        let raw = match s.method {
            0 => packed,
            2 => oodle::decompress(&packed, s.size as usize)?,
            m => bail!("unsupported slot compression {m}"),
        };
        Ok(String::from_utf8(raw)?)
    }

    /// Parses a slot, refusing any slot that would not be written back byte for byte.
    pub fn json(&self, ix: usize, key: &SaveKey) -> Result<Value> {
        let text = self.text(ix, key)?;
        let value: Value = serde_json::from_str(&text)?;
        if serde_json::to_string(&value)? != text { bail!("slot JSON cannot be preserved exactly"); }
        Ok(value)
    }

    /// Replaces one slot. Every other slot keeps its original encrypted bytes.
    pub fn set_json(&mut self, ix: usize, value: &Value, key: &SaveKey) -> Result<()> {
        let raw = serde_json::to_vec(value)?;
        let s = self.slots.get_mut(ix).context("no such slot")?;
        s.block = key.seal(&oodle::store(&raw))?;
        s.size = raw.len() as u32;
        s.method = 2;
        Ok(())
    }
}

/// Builds throwaway saves and a stand-in executable for tests and UI work.
#[cfg(any(test, feature = "dev"))]
pub mod fixture {
    use super::*;
    pub fn key() -> SaveKey { SaveKey(*Key::<Aes256Gcm>::from_slice(&[7; 32])) }
    pub fn exe() -> Vec<u8> {
        let mut out = vec![0; 100];
        out.extend(ANCHOR.encode_utf16().flat_map(u16::to_le_bytes));
        out.extend([0; 4]);
        out.extend([5; 32]);
        out.extend([5 ^ 7; 32]);
        out
    }
    pub fn save(slots: Vec<(String, Value)>) -> Vec<u8> {
        let mut s = Save { head: *b"PBZS\x03\0\0\0", slots: vec![] };
        s.head[6..8].copy_from_slice(&(slots.len() as u16).to_le_bytes());
        for (i, (name, v)) in slots.into_iter().enumerate() {
            s.slots.push(Slot { name, method: 2, flags: 0, size: 0, block: vec![] });
            s.set_json(i, &v, &key()).unwrap();
        }
        s.write(&key()).unwrap()
    }
}
