//! The game build this editor was checked against, and the one that is installed.
use serde::Serialize;
use std::path::Path;

/// Version as the game shows it, and the build number its executable carries.
pub const TESTED: &str = "1.0304629";
const TESTED_BUILD: &str = "304629";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GameVersion { pub tested: &'static str, pub installed: Option<String>, pub matches: bool }

pub fn check(exe: &Path) -> GameVersion { compare(product_version(exe).as_deref()) }

fn compare(product: Option<&str>) -> GameVersion {
    let build = product.and_then(build_number);
    let matches = build == Some(TESTED_BUILD);
    // The executable has only the build number, so other builds are shown by that.
    let installed = if matches { Some(TESTED.to_owned()) } else { build.map(|b| format!("CL-{b}")) };
    GameVersion { tested: TESTED, installed, matches }
}

/// `CL-304629_JKS-17496` -> `304629`
fn build_number(product: &str) -> Option<&str> {
    let rest = product.trim().strip_prefix("CL-")?;
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    (end > 0).then(|| &rest[..end])
}

#[cfg(windows)]
fn product_version(exe: &Path) -> Option<String> {
    use std::{ffi::c_void, os::windows::ffi::OsStrExt, ptr::null_mut};
    use windows_sys::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let path: Vec<u16> = exe.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: the buffer has the size Windows asked for, and VerQueryValueW returns
    // pointers into it together with their length, read before the buffer is dropped.
    unsafe {
        let size = GetFileVersionInfoSizeW(path.as_ptr(), null_mut());
        if size == 0 { return None; }
        let mut data = vec![0u8; size as usize];
        if GetFileVersionInfoW(path.as_ptr(), 0, size, data.as_mut_ptr().cast()) == 0 { return None; }
        let query = |key: &str| -> Option<(*const c_void, usize)> {
            let (mut at, mut len) = (null_mut(), 0);
            (VerQueryValueW(data.as_ptr().cast(), wide(key).as_ptr(), &mut at, &mut len) != 0 && len > 0).then_some((at as *const c_void, len as usize))
        };
        let (table, len) = query("\\VarFileInfo\\Translation")?;
        if len < 4 { return None; }
        let [language, page] = table.cast::<[u16; 2]>().read_unaligned();
        let (text, len) = query(&format!("\\StringFileInfo\\{language:04x}{page:04x}\\ProductVersion"))?;
        let text: Vec<u16> = (0..len).map(|i| text.cast::<u16>().add(i).read_unaligned()).take_while(|c| *c != 0).collect();
        String::from_utf16(&text).ok()
    }
}
#[cfg(not(windows))]
fn product_version(_: &Path) -> Option<String> { None }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_the_tested_build() {
        let same = compare(Some("CL-304629_JKS-17496"));
        assert_eq!((same.installed.as_deref(), same.matches), (Some(TESTED), true));
        let newer = compare(Some("CL-311000_JKS-1"));
        assert_eq!((newer.installed.as_deref(), newer.matches), (Some("CL-311000"), false));
        for unknown in [None, Some("1.0.0.0"), Some("CL-")] { assert_eq!(compare(unknown), GameVersion { tested: TESTED, installed: None, matches: false }); }
    }
}
