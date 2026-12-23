//! Read-only IoStore (utoc/ucas) access.
use crate::{oodle, reader::{decrypt, Reader}};
use anyhow::{anyhow, bail, Context, Result};
use std::{collections::HashMap, fs::{self, File}, io::{Read, Seek, SeekFrom}, path::{Path, PathBuf}};

pub struct IoStore {
    path: PathBuf,
    toc: Vec<u8>,
    count: usize,
    block_size: u64,
    partition: u64,
    encrypted: bool,
    offsets: usize,
    blocks: usize,
    methods: Vec<String>,
    files: HashMap<String, usize>,
}

fn be40(b: &[u8]) -> u64 { b.iter().fold(0, |n, x| n << 8 | *x as u64) }
fn le(b: &[u8]) -> u64 { b.iter().rev().fold(0, |n, x| n << 8 | *x as u64) }

impl IoStore {
    pub fn open(path: &Path) -> Result<Self> {
        let toc = fs::read(path).with_context(|| path.display().to_string())?;
        if toc.get(..16) != Some(b"-==--==--==--==-") {
            bail!("unknown IoStore header");
        }
        let mut r = Reader::at(&toc, 20);
        let mut v = [0usize; 9];
        for x in &mut v { *x = r.u32()? as usize; }
        let [head, count, nblocks, entry, nmethods, mlen, block_size, dir_size, _] = v;
        if head != 144 || entry != 12 || toc.len() < 144 {
            bail!("unsupported IoStore header");
        }
        if block_size == 0 { bail!("unsupported IoStore header"); }
        let flags = toc[80];
        let seeds = Reader::at(&toc, 84).u32()? as usize;
        let partition = Reader::at(&toc, 88).u64()?;
        if partition == 0 { bail!("unsupported IoStore header"); }
        let overflow = Reader::at(&toc, 96).u32()? as usize;
        let offsets = head + count * 12;
        let blocks = offsets + count * 10 + (seeds + overflow) * 4;
        let mut r = Reader::at(&toc, blocks + nblocks * 12);
        let mut methods = vec![String::new()];
        for _ in 0..nmethods {
            methods.push(String::from_utf8_lossy(r.take(mlen)?).trim_end_matches('\0').to_owned());
        }
        if flags & 4 != 0 {
            let sig = r.u32()? as usize;
            r.take(2 * sig + nblocks * 20)?;
        }
        let mut dir = r.take(dir_size)?.to_vec();
        let encrypted = flags & 2 != 0;
        if encrypted { decrypt(&mut dir)?; }
        let mut r = Reader::new(&dir);
        r.fstring()?;
        let mut dirs = Vec::new();
        for _ in 0..r.u32()? { dirs.push([r.u32()?, r.u32()?, r.u32()?, r.u32()?]); }
        let mut leaf = Vec::new();
        for _ in 0..r.u32()? { leaf.push([r.u32()?, r.u32()?, r.u32()?]); }
        let mut names = Vec::new();
        for _ in 0..r.u32()? { names.push(r.fstring()?); }
        const NONE: u32 = u32::MAX;
        let name = |i: u32| names.get(i as usize).context("IoStore name index");
        let mut files = HashMap::new();
        let mut stack = if dirs.is_empty() { vec![] } else { vec![(0u32, String::new())] };
        // Each entry is visited once; more visits mean the links form a loop.
        let (mut seen_dirs, mut seen_files) = (0, 0);
        while let Some((ix, parent)) = stack.pop() {
            seen_dirs += 1;
            if seen_dirs > dirs.len() { bail!("IoStore directory loop"); }
            let [n, child, sibling, mut file] = *dirs.get(ix as usize).context("IoStore directory index")?;
            if sibling != NONE { stack.push((sibling, parent.clone())); }
            let here = if n == NONE { parent } else { format!("{parent}{}/", name(n)?) };
            while file != NONE {
                seen_files += 1;
                if seen_files > leaf.len() { bail!("IoStore file loop"); }
                let [n, next, chunk] = *leaf.get(file as usize).context("IoStore file index")?;
                files.insert(format!("{here}{}", name(n)?).to_lowercase(), chunk as usize);
                file = next;
            }
            if child != NONE { stack.push((child, here)); }
        }
        Ok(Self { path: path.to_owned(), count, block_size: block_size as u64, partition, encrypted, offsets, blocks, methods, files, toc })
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }

    pub fn read(&self, name: &str) -> Result<Vec<u8>> {
        let ix = *self.files.get(&name.to_lowercase()).ok_or_else(|| anyhow!("not in IoStore: {name}"))?;
        if ix >= self.count { bail!("invalid IoStore chunk"); }
        let e = Reader::at(&self.toc, self.offsets + ix * 10).take(10)?;
        let (offset, len) = (be40(&e[..5]), be40(&e[5..]));
        if len == 0 { return Ok(vec![]); }
        let first = offset / self.block_size;
        let mut out = Vec::new();
        for b in first..=(offset + len - 1) / self.block_size {
            let e = Reader::at(&self.toc, self.blocks + b as usize * 12).take(12)?;
            let (disk, packed, raw, method) = (le(&e[..5]), le(&e[5..8]) as usize, le(&e[8..11]) as usize, e[11] as usize);
            let part = disk / self.partition;
            let file = if part == 0 { self.path.with_extension("ucas") } else {
                self.path.with_file_name(format!("{}_s{part}.ucas", self.path.file_stem().unwrap_or_default().to_string_lossy()))
            };
            let mut f = File::open(&file).with_context(|| file.display().to_string())?;
            f.seek(SeekFrom::Start(disk % self.partition))?;
            let mut data = vec![0; if self.encrypted { packed.div_ceil(16) * 16 } else { packed }];
            f.read_exact(&mut data)?;
            if self.encrypted { decrypt(&mut data)?; }
            data.truncate(packed);
            match self.methods.get(method).map(String::as_str) {
                _ if method == 0 => out.extend(data),
                Some("Oodle") => out.extend(oodle::decompress(&data, raw)?),
                other => bail!("unsupported IoStore compression {other:?}"),
            }
        }
        let start = (offset - first * self.block_size) as usize;
        Ok(out.get(start..start + len as usize).context("IoStore chunk size mismatch")?.to_vec())
    }
}
