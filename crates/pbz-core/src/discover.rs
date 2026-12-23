//! Finds the installed game and its saves.
use std::{fs, path::{Path, PathBuf}};

const APP_ID: &str = "4115450";
const FOLDER: &str = "PBZ";

pub fn exe(game: &Path) -> PathBuf { game.join("platform/steam/PBZ.exe") }
pub fn paks(game: &Path) -> PathBuf { game.join("ProjectPBZ/Content/Paks") }
pub fn is_game(path: &Path) -> bool { exe(path).is_file() }

/// Accepts the game folder or anything inside it.
pub fn game_root(path: &Path) -> Option<PathBuf> { path.ancestors().find(|p| is_game(p)).map(Path::to_owned) }

#[cfg(windows)]
fn steam_roots() -> Vec<PathBuf> {
    use winreg::{enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE}, RegKey};
    let read = |hive, key: &str, value: &str| RegKey::predef(hive).open_subkey(key)
        .and_then(|k| k.get_value::<String, _>(value)).ok().map(PathBuf::from);
    let mut out: Vec<PathBuf> = [
        read(HKEY_CURRENT_USER, "Software\\Valve\\Steam", "SteamPath"),
        read(HKEY_LOCAL_MACHINE, "SOFTWARE\\WOW6432Node\\Valve\\Steam", "InstallPath"),
    ].into_iter().flatten().map(|p: PathBuf| PathBuf::from(p.to_string_lossy().replace('/', "\\"))).collect();
    out.push("C:/Program Files (x86)/Steam".into());
    out
}
#[cfg(not(windows))]
fn steam_roots() -> Vec<PathBuf> {
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/Steam")).into_iter().collect()
}

/// Values of one key in Steam's text format (`.vdf`, `.acf`).
fn values(text: &str, key: &str) -> Vec<String> {
    text.lines().filter_map(|l| {
        let mut parts = l.trim().split('"').filter(|p| !p.trim().is_empty());
        (parts.next()? == key).then(|| parts.next().map(|v| v.replace("\\\\", "\\")))?
    }).collect()
}

/// Looks in every Steam library, using the install folder Steam recorded for the game.
fn find_in(roots: &[PathBuf]) -> Option<PathBuf> {
    for root in roots {
        let mut libs = vec![root.clone()];
        if let Ok(text) = fs::read_to_string(root.join("steamapps/libraryfolders.vdf")) {
            libs.extend(values(&text, "path").into_iter().map(PathBuf::from));
        }
        for apps in libs.iter().map(|l| l.join("steamapps")) {
            let recorded = fs::read_to_string(apps.join(format!("appmanifest_{APP_ID}.acf"))).ok()
                .and_then(|t| values(&t, "installdir").into_iter().next());
            let found = recorded.into_iter().chain([FOLDER.to_owned()]).map(|d| apps.join("common").join(d)).find(|g| is_game(g));
            if found.is_some() { return found; }
        }
    }
    None
}

pub fn find_game() -> Option<PathBuf> { find_in(&steam_roots()) }

pub fn saves(game: &Path) -> Vec<PathBuf> {
    // Joined part by part so the path shows one kind of separator.
    let folder = ["ProjectPBZ", "Saved", "SaveGames", "Steam"].iter().fold(game.to_owned(), |p, part| p.join(part));
    let Ok(dir) = fs::read_dir(folder) else { return vec![] };
    let mut out: Vec<_> = dir.flatten().map(|e| e.path().join("PBZSaveGame.sav")).filter(|p| p.is_file()).collect();
    out.sort_by_key(|p| std::cmp::Reverse(p.metadata().and_then(|m| m.modified()).ok()));
    out
}

#[cfg(windows)]
pub fn game_running() -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("tasklist").args(["/FI", "IMAGENAME eq PBZ.exe", "/NH", "/FO", "CSV"])
        .creation_flags(CREATE_NO_WINDOW).output()
        // When the check itself fails, assume the game is running rather than write over its save.
        .map_or(true, |o| !o.status.success() || String::from_utf8_lossy(&o.stdout).to_lowercase().contains("\"pbz.exe\""))
}
#[cfg(not(windows))]
pub fn game_running() -> bool { false }

#[cfg(test)]
mod tests {
    use std::fs;

    #[test]
    fn finds_the_game_in_another_library() {
        let dir = tempfile::tempdir().unwrap();
        let (steam, library) = (dir.path().join("Steam"), dir.path().join("Games"));
        fs::create_dir_all(steam.join("steamapps")).unwrap();
        let game = library.join("steamapps/common/Renamed");
        fs::create_dir_all(game.join("platform/steam")).unwrap();
        fs::write(game.join("platform/steam/PBZ.exe"), b"").unwrap();
        let escaped = library.to_string_lossy().replace('\\', "\\\\");
        fs::write(steam.join("steamapps/libraryfolders.vdf"), format!("\t\t\"path\"\t\t\"{escaped}\"\n")).unwrap();
        fs::write(library.join("steamapps/appmanifest_4115450.acf"), "\t\"installdir\"\t\t\"Renamed\"\n").unwrap();
        assert_eq!(super::find_in(&[steam]), Some(game));
    }
}
