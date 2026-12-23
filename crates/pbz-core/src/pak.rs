//! Read-only Pak v12 access.
use crate::{oodle, reader::{decrypt, Reader}};
use anyhow::{anyhow, bail, Context, Result};
use sha1::{Digest, Sha1};
use std::{collections::HashMap, fs::File, io::{Read, Seek, SeekFrom}, path::{Path, PathBuf}};

const MAX: u64 = 64 << 20;

pub struct Pak {
    path: PathBuf,
    size: u64,
    methods: Vec<String>,
    encoded: Vec<u8>,
    files: HashMap<String, usize>,
}

fn read_at(path: &Path, size: u64, offset: u64, len: u64) -> Result<Vec<u8>> {
    if len > MAX || offset.checked_add(len).map_or(true, |end| end > size) {
        bail!("Pak block out of bounds");
    }
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(offset))?;
    let mut out = vec![0; len as usize];
    file.read_exact(&mut out)?;
    Ok(out)
}

impl Pak {
    pub fn open(path: &Path) -> Result<Self> {
        let size = path.metadata().with_context(|| path.display().to_string())?.len();
        let foot = read_at(path, size, size.checked_sub(221).context("Pak too small")?, 221)?;
        let mut r = Reader::at(&foot, 17);
        let (magic, version, off, len) = (r.u32()?, r.u32()?, r.u64()?, r.u64()?);
        if magic != 0x5A6F_12E1 || version != 12 || foot[16] > 1 {
            bail!("unsupported Pak footer");
        }
        let encrypted = foot[16] == 1;
        let mut methods = vec![String::new()];
        for m in foot[61..221].chunks(32) {
            methods.push(String::from_utf8_lossy(m).trim_end_matches('\0').to_owned());
        }
        let index = |off, len, hash: &[u8]| -> Result<Vec<u8>> {
            let mut data = read_at(path, size, off, len)?;
            if encrypted {
                decrypt(&mut data)?;
            }
            if Sha1::digest(&data).as_slice() != hash {
                bail!("Pak index checksum mismatch");
            }
            Ok(data)
        };
        let main = index(off, len, &foot[41..61])?;
        let mut r = Reader::new(&main);
        if r.fstring()? != "../../../" {
            bail!("unexpected Pak mount point");
        }
        r.u32()?;
        r.take(8)?;
        let mut directory = None;
        for part in 0..2 {
            if r.u32()? != 0 {
                let (off, len, hash) = (r.u64()?, r.u64()?, r.take(20)?);
                if part == 1 {
                    directory = Some(index(off, len, hash)?);
                }
            }
        }
        let n = r.u32()? as usize;
        let encoded = r.take(n)?.to_vec();
        let directory = directory.context("Pak directory index is absent")?;
        let mut d = Reader::new(&directory);
        let mut files = HashMap::new();
        for _ in 0..d.u32()? {
            let prefix = d.fstring()?;
            for _ in 0..d.u32()? {
                let name = d.fstring()?;
                let at = d.i32()?;
                if at >= 0 {
                    files.insert(format!("{}{}", prefix.trim_start_matches('/'), name).to_lowercase(), at as usize);
                }
            }
        }
        Ok(Self { path: path.to_owned(), size, methods, encoded, files })
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }

    pub fn read(&self, name: &str) -> Result<Vec<u8>> {
        let at = *self.files.get(&name.to_lowercase()).ok_or_else(|| anyhow!("not in Pak: {name}"))?;
        let mut r = Reader::at(&self.encoded, at);
        let bits = r.u32()?;
        let method = (bits >> 23 & 0x3F) as usize;
        let encrypted = bits & 1 << 22 != 0;
        let count = (bits >> 6 & 0xFFFF) as usize;
        let block = match bits & 0x3F { 0x3F => r.u32()? as u64, b => (b as u64) << 11 };
        let mut var = |bit: u32| -> Result<u64> { if bits & 1 << bit != 0 { Ok(r.u32()? as u64) } else { r.u64() } };
        let (offset, raw) = (var(31)?, var(30)?);
        let packed = if method != 0 { var(29)? } else { raw };
        if raw > MAX || packed > MAX {
            bail!("Pak member too large");
        }
        let lens: Vec<u64> = if method == 0 || (count == 1 && !encrypted) { vec![packed] }
            else { (0..count).map(|_| r.u32().map(u64::from)).collect::<Result<_>>()? };
        let header = 53 + if method != 0 { 4 + 16 * count as u64 } else { 0 };
        let padded = |n: u64| if encrypted { n.div_ceil(16) * 16 } else { n };
        let mut data = read_at(&self.path, self.size, offset + header, lens.iter().map(|n| padded(*n)).sum())?;
        let (mut out, mut pos) = (Vec::with_capacity(raw as usize), 0usize);
        for n in lens {
            let end = pos + padded(n) as usize;
            if encrypted {
                decrypt(&mut data[pos..end])?;
            }
            let body = &data[pos..pos + n as usize];
            pos = end;
            let want = (raw as usize - out.len()).min(if block == 0 { raw as usize } else { block as usize });
            match self.methods.get(method).map(String::as_str) {
                _ if method == 0 => out.extend_from_slice(body),
                Some("Oodle") => out.extend(oodle::decompress(body, want)?),
                other => bail!("unsupported Pak compression {other:?}"),
            }
        }
        if out.len() as u64 != raw {
            bail!("Pak member size mismatch");
        }
        Ok(out)
    }
}
