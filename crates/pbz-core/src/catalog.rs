//! Item list built from the installed game: ids, limits and localized names.
use crate::{iostore::IoStore, locres, pak::Pak, reader::{utf16, Reader}, texture};
use anyhow::{bail, Context, Result};
use memchr::memmem;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::Path};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind { Goods, Weapon, Phantom, Accessory, Medicine }

const TABLES: [(Kind, &str); 5] = [
    (Kind::Goods, "Item/DT_InventoryData"),
    (Kind::Weapon, "UI/DT_WeaponData"),
    (Kind::Phantom, "UI/DT_ShaqiWeaponData"),
    (Kind::Accessory, "UI/DT_Accessory"),
    (Kind::Medicine, "UI/DT_MedicineTable"),
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub kind: Kind,
    pub id: String,
    pub row: String,
    /// Localized name, or None when the game has no text for the item.
    pub name: Option<String>,
    pub description: String,
    /// Accessories only: polish levels available before any re-acquisition.
    pub base_level: Option<u32>,
    /// Game package of the item's picture, such as `/Game/.../T_AC_Loot`.
    #[serde(default)]
    pub icon: Option<String>,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Catalog {
    pub language: String,
    pub items: Vec<Item>,
}

pub struct Game { pak: Pak, store: IoStore }

struct Row { name: String, id: String, keys: Vec<String>, paths: Vec<String> }

impl Game {
    /// `paks` is `ProjectPBZ/Content/Paks` inside the game folder.
    pub fn open(paks: &Path) -> Result<Self> {
        Ok(Self {
            pak: Pak::open(&paks.join("ProjectPBZ-Windows.pak"))?,
            store: IoStore::open(&paks.join("ProjectPBZ-Windows.utoc"))?,
        })
    }

    pub fn languages(&self) -> Vec<String> {
        let mut out: Vec<String> = self.pak.names()
            .filter_map(|n| n.strip_prefix("projectpbz/content/localization/game/")?.strip_suffix("/game.locres"))
            .map(str::to_owned).collect();
        out.sort();
        out
    }

    /// The picture at a `/Game/...` package path, as a `data:` URL.
    pub fn picture(&self, package: &str, side: u32) -> Result<String> {
        let rest = package.strip_prefix("/Game/").context("not a game package")?;
        texture::thumbnail(&self.store.read(&format!("ProjectPBZ/Content/{rest}.uasset"))?, side)
    }

    pub fn catalog(&self, language: &str) -> Result<Catalog> {
        let text = locres::parse(&self.pak.read(&format!("ProjectPBZ/Content/Localization/Game/{language}/Game.locres"))?)?;
        let mut items: Vec<Item> = Vec::new();
        let mut seen: HashMap<(Kind, String), usize> = HashMap::new();
        for (kind, table) in TABLES {
            let data = self.store.read(&format!("ProjectPBZ/Content/PBZContent/DataTable/{table}.uasset"))?;
            for row in rows(&data, kind).with_context(|| table.to_owned())? {
                if row.id.is_empty() || row.id == "None" { continue; }
                let key = (kind, row.id.to_lowercase());
                if seen.contains_key(&key) { continue; }
                seen.insert(key, items.len());
                items.push(describe(kind, row, &text));
            }
        }
        Ok(Catalog { language: language.to_owned(), items })
    }
}

fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut tag = false;
    for c in text.chars() {
        match c { '<' => tag = true, '>' if tag => tag = false, c if !tag => out.push(c), _ => {} }
    }
    out.trim().to_owned()
}

fn describe(kind: Kind, row: Row, text: &HashMap<String, String>) -> Item {
    let is_text = |k: &str| k.contains("Des") || k.contains("Func");
    let title = match kind {
        Kind::Weapon | Kind::Phantom => row.keys.first(),
        _ => row.keys.iter().find(|k| text.contains_key(*k)),
    };
    // Some records have no title and start with their body text.
    let name = title.filter(|k| !is_text(k) || text.get(*k).is_some_and(|t| t.contains("<LetterBold")))
        .and_then(|k| text.get(k))
        .and_then(|t| plain(t).lines().map(str::trim).find(|l| !l.is_empty()).map(str::to_owned));
    let mut parts: Vec<String> = Vec::new();
    for k in row.keys.iter().filter(|k| is_text(k)) {
        if let Some(t) = text.get(k).map(|t| plain(t)).filter(|t| !t.is_empty()) {
            if !parts.contains(&t) { parts.push(t); }
        }
    }
    parts.truncate(2);
    // Letters and pages without a title are listed by the start of their text.
    let name = name.or_else(|| (kind == Kind::Goods).then(|| parts.first()?.lines().map(str::trim).find(|l| !l.is_empty())
        .map(|l| if l.chars().count() > 32 { l.chars().take(32).chain(['…']).collect() } else { l.to_owned() })).flatten());
    let base_level = (kind == Kind::Accessory).then(|| row.keys.iter().filter_map(|k| {
        let (a, b) = k.strip_prefix("Item_Accessory_")?.split_once('_')?;
        a.parse::<u32>().ok()?;
        b.parse::<u32>().ok()
    }).max().unwrap_or(0));
    let icon = pick_icon(kind, &row.paths);
    Item { kind, id: row.id, row: row.name, name, description: parts.join("\n\n"), base_level, icon }
}

/// A row refers to many pictures (map markers, glows, previews); this picks the inventory one.
fn pick_icon(kind: Kind, paths: &[String]) -> Option<String> {
    let wanted: &[&str] = match kind {
        Kind::Weapon => &["/Hud/Art/Icon_Hud_Weapon_"],
        Kind::Phantom => &["/Hud/Art/Icon_Hud_ShaqiWeapon_"],
        Kind::Accessory => &["/UINew/items/T_"],
        Kind::Medicine => &["/Hud/Medicine/T_Icon_BloodBottle_", "/Hud/Medicine/T_Icon_Medicine_", "/Hud/Medicine/T_Icon_Hud_"],
        Kind::Goods => &["/UINew/items/", "/UINew/Material/", "/NeedItem/"],
    };
    // `T_Accessories_S_` is a small stand-in that most accessories share; their own picture follows it.
    let plain = |p: &&String| !p.contains("_FX_") && !p.contains("/T_Accessories_S_") && !p.ends_with("_w") && !p.ends_with("_W");
    wanted.iter().find_map(|w| paths.iter().filter(plain).find(|p| p.contains(w)))
        .or_else(|| wanted.iter().find_map(|w| paths.iter().find(|p| p.contains(w) && !p.contains("_FX_"))))
        .cloned()
}

/// Package name batch of a UE 5.6 Zen package.
fn names(data: &[u8]) -> Result<Vec<String>> {
    let mut r = Reader::at(data, 60);
    let (count, total) = (r.u32()? as usize, r.u32()? as usize);
    if count == 0 || count >= 200_000 { bail!("unsupported name batch"); }
    let head = 76 + count * 8;
    let mut body = Reader::at(data, head + count * 2);
    let start = body.pos;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let h = Reader::at(data, head + i * 2).take(2)?;
        let h = u16::from_be_bytes([h[0], h[1]]);
        let n = (h & 0x7FFF) as usize;
        out.push(if h & 0x8000 != 0 { utf16(body.take(n * 2)?)? } else { String::from_utf8(body.take(n)?.to_vec())? });
    }
    if body.pos - start != total { bail!("name batch size mismatch"); }
    Ok(out)
}

fn rows(data: &[u8], kind: Kind) -> Result<Vec<Row>> {
    let names = names(data)?;
    let pair = |at: usize| -> Result<(usize, u32)> { let mut r = Reader::at(data, at); Ok((r.u32()? as usize, r.u32()?)) };
    let fname = |(i, n): (usize, u32)| -> Result<String> {
        let base = names.get(i).context("name index")?;
        Ok(if n == 0 { base.clone() } else { format!("{base}_{}", n - 1) })
    };
    let head = Reader::at(data, 4).u32()? as usize;
    let declared = Reader::at(data, head + 10).u32()? as usize;
    let start = head + 14;
    let armed = matches!(kind, Kind::Weapon | Kind::Phantom);
    let mut starts = Vec::new();
    let mut ends: Vec<usize>;
    if armed {
        let tag = if kind == Kind::Weapon { "Weapon.Slot.Main" } else { "Weapon.Slot.ShaChi" };
        let ix = names.iter().position(|n| n == tag).context("weapon slot tag")? as u32;
        let mut sig = ix.to_le_bytes().to_vec();
        sig.extend([0, 0, 0, 0, 0x80, 0x03, 0x01, 0x80, 0x03, 0x01]);
        ends = memmem::find_iter(data, &sig).map(|p| p + sig.len()).collect();
        if ends.last() != Some(&data.len()) { bail!("weapon table end mismatch"); }
        starts.push(start);
        starts.extend(&ends[..ends.len() - 1]);
    } else {
        let schema = Reader::at(data, start + 8).take(2)?;
        for p in start..data.len().saturating_sub(12) {
            let (i, n) = pair(p)?;
            if i < names.len() && n == 0 && &data[p + 8..p + 10] == schema { starts.push(p); }
        }
        ends = starts.iter().skip(1).copied().collect();
        ends.push(data.len());
    }
    if starts.len() != declared { bail!("row count {} != {declared}", starts.len()); }
    let mut out = Vec::with_capacity(declared);
    for (p, end) in starts.into_iter().zip(ends) {
        if p > end || end < 24 || end > data.len() { bail!("damaged table row"); }
        let mut id = pair(end - if armed { 24 } else { 17 })?;
        // Some goods carry a trailing tag after the id.
        if kind == Kind::Goods && (id.0 >= names.len() || id.1 > 1_000_000) { id = pair(end - 24)?; }
        let raw = &data[p..end];
        let marker = b"\x08\0\0\0Default\0";
        let mut keys: Vec<String> = Vec::new();
        for m in memmem::find_iter(raw, marker) {
            if let Ok(k) = Reader::at(raw, m + marker.len()).fstring() {
                if !k.is_empty() && !keys.contains(&k) { keys.push(k); }
            }
        }
        // Asset references are a package name followed by the object name inside it.
        let mut paths: Vec<String> = Vec::new();
        for q in p..end.saturating_sub(15) {
            let (package, object) = (pair(q)?, pair(q + 8)?);
            if names.get(package.0).is_some_and(|n| n.starts_with("/Game/")) && object.0 < names.len() {
                let (package, object) = (fname(package)?, fname(object)?);
                if package.rsplit('/').next() == Some(object.as_str()) && !paths.contains(&package) { paths.push(package); }
            }
        }
        out.push(Row { name: fname(pair(p)?)?, id: fname(id)?, keys, paths });
    }
    Ok(out)
}

#[cfg(test)]
mod damaged_tables {
    use super::*;
    #[test]
    fn unexpected_data_is_an_error_not_a_crash() {
        // A readable name table over a table that declares no rows and contains none.
        let mut data = vec![0u8; 128];
        (data[60], data[64], data[85], data[86]) = (1, 1, 1, b'a');
        (data[14], data[22]) = (9, 9);
        assert!(rows(&data, Kind::Goods).map_or(true, |r| r.is_empty()));
    }
}

#[cfg(test)]
mod icons {
    use super::*;
    #[test]
    fn accessories_use_their_own_picture() {
        let paths = ["T_Accessories_S_12", "T_AC_Loot_w", "T_FX_Accessory_Glow_Large", "T_AC_Loot"].map(|n| format!("/Game/PBZContent/UI/UINew/items/{n}"));
        assert_eq!(pick_icon(Kind::Accessory, &paths).as_deref(), Some(paths[3].as_str()));
        assert_eq!(pick_icon(Kind::Accessory, &paths[..1]).as_deref(), Some(paths[0].as_str()));
    }
}
