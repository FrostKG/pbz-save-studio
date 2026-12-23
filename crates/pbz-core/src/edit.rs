//! Edit rules. Every operation works on the parsed JSON of one slot.
use crate::catalog::{Catalog, Item, Kind};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

type Obj = Map<String, Value>;

pub const GEAR: [Kind; 4] = [Kind::Weapon, Kind::Phantom, Kind::Accessory, Kind::Medicine];
const SECTIONS: [&str; 5] = ["InventoryInfos", "MainWeaponInfos", "ShaChiWeaponInfo", "AccessoryInfos", "MedicineInfos"];
/// Scene-only copies of Sanguine. The game sets its own limits on them.
const SCENE_WEAPONS: [&str; 4] = ["Tang_HorseCartCombat", "TangPrologue", "HeiMoShangPrologue", "WoodenSword"];
const STONES: [&str; 4] = ["Item_001", "Item_Piece_001", "Item_002", "Item_Piece_002"];
const FINAL_NODES: [&str; 3] = ["HeiShi8", "ShaChiHuPo8", "MemoryFlower8"];
/// Six-petal flowers, the only ones Ability Training counts.
pub const LARGE_FLOWERS: [(&str, [&str; 6]); 10] = [
    ("FA_0205", ["F_02051", "F_02052", "F_02053", "F_02054", "F_02055", "F_02056"]),
    ("FA_0300", ["F_03002", "F_03003", "F_03004", "F_03005", "F_03006", "F_03007"]),
    ("FA_0501", ["F_05011", "F_05012", "F_05013", "F_05014", "F_05015", "F_05016"]),
    ("FA_0603", ["F_06031", "F_06032", "F_06036", "F_06033", "F_06034", "F_06035"]),
    ("FA_0604", ["F_06041", "F_06042", "F_06043", "F_06044", "F_06045", "F_06046"]),
    ("FA_0801", ["F_08011", "F_08012", "F_08013", "F_08014", "F_08015", "F_08016"]),
    ("FA_1200", ["FS_12001", "FS_12002", "FS_12003", "FS_12004", "F_12001", "FS_14001"]),
    ("FA_1800", ["FS_18001", "FS_18003", "FS_18004", "FS_18002", "FS_18005", "FS_18006"]),
    ("FA_1802", ["F_18021", "F_18022", "F_18023", "F_18024", "F_18025", "F_18026"]),
    ("FA_7000", ["F_70001", "F_70002", "F_70003", "F_70004", "F_70005", "F_70006"]),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Group { Stone, Material, Flower, Text, Story }

pub fn group(id: &str) -> Group {
    let any = |p: &[&str]| p.iter().any(|p| id.starts_with(p));
    if STONES.contains(&id) { Group::Stone }
    else if any(&["Weapon_Material", "Medi_Material", "Ac_Material", "TU_", "Item_Traversing", "I_060002", "Return_"]) { Group::Material }
    else if any(&["FA_", "F_", "FS_"]) { Group::Flower }
    else if any(&["Page_", "R_", "Book_"]) { Group::Text }
    else { Group::Story }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Op {
    SetCycle { value: u32 },
    SetGear { kind: Kind, id: String, level: u32, rank: u32 },
    AddGear { kind: Kind, id: String },
    RemoveGear { kind: Kind, id: String },
    MaxGear { kinds: Vec<Kind>, add_missing: bool },
    RemoveUnreleased,
    SetAmount { id: String, amount: u32 },
    SetDust { value: u32 },
    SetAbility { node: String, value: u32 },
    MaxAbilities,
    CompleteFlowers,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Parts { pub cycle: bool, pub gear: bool, pub skills: bool, pub stones: bool, pub flowers: bool, pub dust: bool, pub materials: bool }

fn section(kind: Kind) -> (&'static str, &'static str) {
    match kind {
        Kind::Weapon => ("MainWeaponInfos", "WeaponLevel"),
        Kind::Phantom => ("ShaChiWeaponInfo", "ShaChiWeaponLevel"),
        Kind::Accessory => ("AccessoryInfos", "CurrentLevel"),
        Kind::Medicine => ("MedicineInfos", "CurrentLevel"),
        Kind::Goods => ("InventoryInfos", "CurrentAmount"),
    }
}

fn num(v: &Value, key: &str) -> u32 { v.get(key).and_then(Value::as_u64).unwrap_or(0) as u32 }
fn obj<'a>(v: &'a mut Value, key: &str) -> Result<&'a mut Obj> {
    v.get_mut(key).and_then(Value::as_object_mut).with_context(|| format!("missing {key}"))
}
fn infos<'a>(v: &'a mut Value, name: &str) -> Result<&'a mut Obj> {
    let inv = obj(v, "Inventory")?;
    inv.entry(name).or_insert_with(|| json!({})).as_object_mut().with_context(|| format!("missing {name}"))
}
fn read<'a>(v: &'a Value, name: &str) -> Option<&'a Obj> { v.get("Inventory")?.get(name)?.as_object() }
/// Item ids are case-insensitive in the game (`KuYe` is stored as `Kuye`).
fn find(map: &Obj, id: &str) -> Option<String> {
    if map.contains_key(id) { return Some(id.to_owned()); }
    map.keys().find(|k| k.eq_ignore_ascii_case(id)).cloned()
}
pub fn cycle(slot: &Value) -> Option<u32> { slot.get("PBZGameSystem")?.get("CycleCount")?.as_u64().map(|n| n as u32) }
fn now(slot: &Value) -> String { slot["PBZGameSystem"]["DateTimeString"].as_str().unwrap_or("2026.10.29-00.00.00").to_owned() }

pub fn cap(kind: Kind, rank: u32, base: Option<u32>) -> u32 {
    match kind {
        Kind::Weapon | Kind::Phantom => 30 + 5 * rank.min(6),
        Kind::Accessory => base.unwrap_or(1) + rank.min(6),
        Kind::Medicine => 6,
        Kind::Goods => 0,
    }
}
pub fn ability_cap(node: &str, cycle: u32) -> u32 { if FINAL_NODES.contains(&node) { 5 * cycle.min(6) } else { 1 } }
fn natural_rank(cycle: u32, acquired: u32) -> u32 { if acquired == cycle { cycle } else { cycle.saturating_sub(1) } }
fn is_scene(id: &str) -> bool { SCENE_WEAPONS.iter().any(|s| s.eq_ignore_ascii_case(id)) }

fn equipped(slot: &Value, id: &str) -> bool {
    let Some(inv) = slot.get("Inventory").and_then(Value::as_object) else { return false };
    let hit = |v: &Value| v.as_str().is_some_and(|s| s.eq_ignore_ascii_case(id));
    inv.values().any(|v| hit(v) || v.as_array().is_some_and(|a| a.iter().any(hit)))
}

fn set_gear(rec: &mut Obj, kind: Kind, level: u32, rank: u32) {
    rec.insert(section(kind).1.to_owned(), level.into());
    if rank > 0 { rec.insert("ReincarnationCount".into(), rank.into()); } else { rec.shift_remove("ReincarnationCount"); }
}
fn level_of(rec: &Value, kind: Kind) -> u32 {
    // A weapon that was never upgraded has no level field.
    match rec.get(section(kind).1) { Some(v) => v.as_u64().unwrap_or(0) as u32, None => matches!(kind, Kind::Weapon | Kind::Phantom) as u32 }
}
fn new_gear(kind: Kind, time: &str, acquired: u32) -> Value {
    match kind {
        Kind::Weapon => json!({"DateTime": time, "WeaponLevel": 1, "AlreadySnapSoul": 0, "HasUIRedPoint": false, "AcquiredCycle": acquired, "FirstAcquiredCycle": acquired}),
        Kind::Phantom => json!({"ShaChiWeaponLevel": 1, "AcquiredCycle": acquired, "FirstAcquiredCycle": acquired, "DirtyTime": time, "AlreadySnapSoul": false, "HasUIRedPoint": false}),
        Kind::Medicine => json!({"CurrentLevel": 0, "AlreadyHasUIRedPoint": false, "CurrentTime": 1, "MaxTime": 1, "BuffRemainTime": 0, "DirtyTime": time, "AcquiredCycle": acquired}),
        _ => json!({"CurrentLevel": 0, "HasUIRedPoint": false, "DirtyTime": time, "AcquiredCycle": acquired}),
    }
}
fn new_goods(time: &str, amount: u32, acquired: u32) -> Value {
    json!({"CurrentAmount": amount, "MaxAmount": amount, "FirstAddTime": time, "DirtyTime": time, "AcquiredCycle": acquired})
}

/// Changes the cycle and carries this cycle's pickups along, so the game still
/// treats keys, barrier-opening Phantom Edges and the like as picked up.
fn set_cycle(slot: &mut Value, value: u32) -> Result<()> {
    if value > 99 { bail!("@cycle_range"); }
    let old = cycle(slot).context("@not_progress")?;
    obj(slot, "PBZGameSystem")?.insert("CycleCount".into(), value.into());
    for name in SECTIONS {
        for rec in infos(slot, name)?.values_mut().filter_map(Value::as_object_mut) {
            for (key, moves) in [("AcquiredCycle", true), ("FirstAcquiredCycle", false)] {
                let Some(n) = rec.get(key).and_then(Value::as_u64).map(|n| n as u32) else { continue };
                if (moves && n == old) || n > value { rec.insert(key.into(), value.into()); }
            }
        }
    }
    Ok(())
}

fn catalog_item<'a>(cat: &'a Catalog, kind: Kind, id: &str) -> Option<&'a Item> {
    cat.items.iter().find(|i| i.kind == kind && i.id.eq_ignore_ascii_case(id))
}
fn released<'a>(cat: &'a Catalog, kind: Kind, id: &str) -> Option<&'a Item> {
    catalog_item(cat, kind, id).filter(|i| i.name.is_some())
}

pub fn apply(slot: &mut Value, op: &Op, cat: &Catalog) -> Result<()> {
    let c = cycle(slot).context("@not_progress")?;
    let time = now(slot);
    let earlier = c.saturating_sub(1);
    match op {
        Op::SetCycle { value } => set_cycle(slot, *value)?,
        Op::SetGear { kind, id, level, rank } => {
            let base = catalog_item(cat, *kind, id).and_then(|i| i.base_level);
            if *rank > 99 || *level > cap(*kind, *rank, base) { bail!("@level_over_cap"); }
            let map = infos(slot, section(*kind).0)?;
            let key = find(map, id).context("@not_owned")?;
            set_gear(map[&key].as_object_mut().context("bad record")?, *kind, *level, *rank);
        }
        Op::AddGear { kind, id } => {
            let item = released(cat, *kind, id).context("@unreleased")?;
            let map = infos(slot, section(*kind).0)?;
            if find(map, id).is_some() { bail!("@already_owned"); }
            map.insert(item.id.clone(), new_gear(*kind, &time, earlier));
        }
        Op::RemoveGear { kind, id } => {
            if equipped(slot, id) { bail!("@equipped"); }
            let map = infos(slot, section(*kind).0)?;
            let key = find(map, id).context("@not_owned")?;
            map.shift_remove(&key);
        }
        Op::RemoveUnreleased => {
            if cat.items.is_empty() { bail!("@need_game"); }
            for kind in GEAR {
                let ids: Vec<String> = read(slot, section(kind).0).into_iter().flat_map(Map::keys)
                    .filter(|id| catalog_item(cat, kind, id).is_some_and(|i| i.name.is_none()) && !equipped(slot, id)).cloned().collect();
                let map = infos(slot, section(kind).0)?;
                for id in ids { map.shift_remove(&id); }
            }
        }
        Op::MaxGear { kinds, add_missing } => {
            if cat.items.is_empty() { bail!("@need_game"); }
            for kind in kinds.iter().copied().filter(|k| *k != Kind::Goods) {
                let map = infos(slot, section(kind).0)?;
                for item in cat.items.iter().filter(|i| i.kind == kind && i.name.is_some() && !is_scene(&i.id)) {
                    let key = match find(map, &item.id) {
                        Some(k) => k,
                        None if *add_missing => { map.insert(item.id.clone(), new_gear(kind, &time, earlier)); item.id.clone() }
                        None => continue,
                    };
                    let rec = &mut map[&key];
                    let had = num(rec, "ReincarnationCount");
                    let rank = if kind == Kind::Medicine { had } else { had.max(natural_rank(c, num(rec, "AcquiredCycle"))) };
                    let level = level_of(rec, kind).max(cap(kind, rank, item.base_level));
                    set_gear(rec.as_object_mut().context("bad record")?, kind, level, rank);
                }
            }
        }
        Op::SetAmount { id, amount } => {
            if *amount > 99_999 || !matches!(group(id), Group::Stone | Group::Material) { bail!("@amount_range"); }
            put_amount(infos(slot, "InventoryInfos")?, id, *amount, &time, c);
        }
        Op::SetDust { value } => {
            if *value > 999_999_999 { bail!("@amount_range"); }
            obj(slot, "Player")?.insert("Dust".into(), (*value).into());
        }
        Op::SetAbility { node, value } => {
            let max = if FINAL_NODES.contains(&node.as_str()) { 30 } else { 1 };
            let nodes = abilities(slot)?;
            if !nodes.contains_key(node) || *value > max { bail!("@ability_range"); }
            nodes.insert(node.clone(), (*value).into());
        }
        Op::MaxAbilities => for (node, v) in abilities(slot)?.iter_mut() {
            let best = v.as_u64().unwrap_or(0).max(ability_cap(node, c) as u64);
            *v = best.into();
        },
        Op::CompleteFlowers => {
            let map = infos(slot, "InventoryInfos")?;
            for id in LARGE_FLOWERS.iter().flat_map(|(f, p)| p.iter().chain([f])) {
                match find(map, id) {
                    Some(k) if num(&map[&k], "CurrentAmount") > 0 => {}
                    _ => put_amount(map, id, 1, &time, earlier),
                }
            }
        }
    }
    Ok(())
}

fn abilities(slot: &mut Value) -> Result<&mut Obj> { obj(obj_value(slot, "AbilityNode_RenewalHun")?, "AbilityNodes") }
fn obj_value<'a>(v: &'a mut Value, key: &str) -> Result<&'a mut Value> { v.get_mut(key).with_context(|| format!("missing {key}")) }

fn put_amount(map: &mut Obj, id: &str, amount: u32, time: &str, acquired: u32) {
    match find(map, id).and_then(|k| map.get_mut(&k)).and_then(Value::as_object_mut) {
        Some(rec) => {
            let max = rec.get("MaxAmount").and_then(Value::as_u64).unwrap_or(0).max(amount as u64);
            rec.insert("CurrentAmount".into(), amount.into());
            rec.insert("MaxAmount".into(), max.into());
        }
        None => { map.insert(id.to_owned(), new_goods(time, amount, acquired)); }
    }
}

/// Copies gear and growth from `src` while `dst` keeps its story, map and keys.
pub fn transplant(dst: &mut Value, src: &Value, parts: Parts, cat: &Catalog) -> Result<()> {
    if cat.items.is_empty() { bail!("@need_game"); }
    let from = cycle(src).context("@not_progress")?;
    if parts.cycle { set_cycle(dst, from)?; }
    let c = cycle(dst).context("@not_progress")?;
    let (time, earlier) = (now(dst), c.saturating_sub(1));
    if parts.gear {
        for kind in GEAR {
            let Some(list) = read(src, section(kind).0) else { continue };
            let map = infos(dst, section(kind).0)?;
            for (id, rec) in list {
                let Some(item) = released(cat, kind, id) else { continue };
                if is_scene(id) { continue; }
                let mut new = rec.as_object().context("bad record")?.clone();
                // Nothing may claim more re-acquisitions than the target playthrough allows.
                let mut rank = num(rec, "ReincarnationCount").min(c);
                let level = |rank: u32| level_of(rec, kind).min(cap(kind, rank, item.base_level));
                match find(map, id) {
                    Some(key) => {
                        let old = map[&key].clone();
                        for k in ["AcquiredCycle", "FirstAcquiredCycle", "CurrentTime"] {
                            if let Some(v) = old.get(k) { new.insert(k.into(), v.clone()); }
                        }
                        if parts.cycle && rank > 0 && kind != Kind::Medicine { rank = rank.max(natural_rank(c, num(&old, "AcquiredCycle"))); }
                        rank = rank.max(num(&old, "ReincarnationCount"));
                        set_gear(&mut new, kind, level(rank).max(level_of(&old, kind)), rank);
                        map.insert(key, Value::Object(new));
                    }
                    None => {
                        for k in ["AcquiredCycle", "FirstAcquiredCycle"] {
                            if let Some(n) = new.get(k).and_then(Value::as_u64) { new.insert(k.into(), n.min(earlier as u64).into()); }
                        }
                        rank = rank.min(earlier);
                        set_gear(&mut new, kind, level(rank), rank);
                        map.insert(id.clone(), Value::Object(new));
                    }
                }
            }
        }
    }
    if parts.skills {
        let nodes = src["AbilityNode_RenewalHun"]["AbilityNodes"].as_object().context("missing abilities")?;
        for (k, v) in abilities(dst)?.iter_mut() {
            // Like gear, a skill only goes up, and only as far as this playthrough allows.
            if let Some(n) = nodes.get(k).and_then(Value::as_u64) {
                let n = n.min(ability_cap(k, c) as u64);
                if n > v.as_u64().unwrap_or(0) { *v = n.into(); }
            }
        }
    }
    if parts.dust { if let Some(dust) = src["Player"].get("Dust") { obj(dst, "Player")?.insert("Dust".into(), dust.clone()); } }
    if let Some(list) = read(src, "InventoryInfos") {
        let map = infos(dst, "InventoryInfos")?;
        for (id, rec) in list {
            let n = num(rec, "CurrentAmount");
            match group(id) {
                Group::Stone if parts.stones => put_amount(map, id, n, &time, c),
                Group::Material if parts.materials => put_amount(map, id, n, &time, earlier),
                Group::Flower if parts.flowers && n > 0 => if !find(map, id).is_some_and(|k| num(&map[&k], "CurrentAmount") > 0) {
                    put_amount(map, id, 1, &time, earlier);
                },
                _ => {}
            }
        }
    }
    Ok(())
}

// ---- views -----------------------------------------------------------------

#[derive(Serialize)]
pub struct GearRow { id: String, name: Option<String>, description: String, owned: bool, level: u32, rank: u32, cap: u32, max: u32, this_cycle: bool, equipped: bool, scene: bool, tempered: Option<bool> }
#[derive(Serialize)]
pub struct GoodsRow { id: String, name: Option<String>, description: String, group: Group, amount: u32, editable: bool }
#[derive(Serialize)]
pub struct Petal { id: String, name: Option<String>, owned: bool }
#[derive(Serialize)]
pub struct FlowerRow { id: String, name: Option<String>, complete: bool, petals: Vec<Petal> }
#[derive(Serialize)]
pub struct AbilityRow { node: String, value: u32, cap: u32, max: u32 }
#[derive(Serialize)]
pub struct SlotView { cycle: u32, dust: u32, days: Option<u32>, gear: Map<String, Value>, goods: Vec<GoodsRow>, flowers: Vec<FlowerRow>, abilities: Vec<AbilityRow> }

pub fn view(slot: &Value, cat: &Catalog) -> Result<SlotView> {
    let c = cycle(slot).context("@not_progress")?;
    let empty = Map::new();
    let mut gear = Map::new();
    for kind in GEAR {
        let map = read(slot, section(kind).0).unwrap_or(&empty);
        let mut out = Vec::new();
        let row = |id: &str, item: Option<&Item>, rec: Option<&Value>| {
            let rank = rec.map_or(0, |r| num(r, "ReincarnationCount"));
            let base = item.and_then(|i| i.base_level);
            GearRow {
                id: id.to_owned(), name: item.and_then(|i| i.name.clone()), description: item.map(|i| i.description.clone()).unwrap_or_default(),
                owned: rec.is_some(), level: rec.map_or(0, |r| level_of(r, kind)), rank, cap: cap(kind, rank, base), max: cap(kind, 6, base),
                this_cycle: rec.is_some_and(|r| num(r, "AcquiredCycle") == c), equipped: rec.is_some() && equipped(slot, id), scene: is_scene(id),
                tempered: rec.and_then(|r| r.get("AlreadySnapSoul")).map(|v| v.as_bool().unwrap_or(v.as_u64().unwrap_or(0) > 0)),
            }
        };
        for (id, rec) in map { out.push(row(id, catalog_item(cat, kind, id), Some(rec))); }
        for item in cat.items.iter().filter(|i| i.kind == kind && i.name.is_some() && !is_scene(&i.id)) {
            if find(map, &item.id).is_none() { out.push(row(&item.id, Some(item), None)); }
        }
        gear.insert(serde_json::to_value(kind)?.as_str().unwrap_or_default().to_owned(), serde_json::to_value(out)?);
    }
    let map = read(slot, "InventoryInfos").unwrap_or(&empty);
    let amount = |id: &str| find(map, id).map_or(0, |k| num(&map[&k], "CurrentAmount"));
    let name = |id: &str| catalog_item(cat, Kind::Goods, id);
    let mut ids: Vec<&str> = STONES.to_vec();
    ids.extend(map.keys().map(String::as_str).filter(|i| !STONES.contains(i)));
    let known: std::collections::HashSet<String> = ids.iter().map(|i| i.to_lowercase()).collect();
    ids.extend(cat.items.iter().filter(|i| i.kind == Kind::Goods && i.name.is_some() && group(&i.id) == Group::Material && !known.contains(&i.id.to_lowercase())).map(|i| i.id.as_str()));
    let goods = ids.into_iter().map(|id| {
        let (g, item) = (group(id), name(id));
        GoodsRow { id: id.to_owned(), name: item.and_then(|i| i.name.clone()), description: item.map(|i| i.description.clone()).unwrap_or_default(), group: g, amount: amount(id), editable: matches!(g, Group::Stone | Group::Material) }
    }).collect();
    let flowers = LARGE_FLOWERS.iter().map(|(f, petals)| FlowerRow {
        id: f.to_string(), name: name(f).and_then(|i| i.name.clone()), complete: amount(f) > 0,
        petals: petals.iter().map(|p| Petal { id: p.to_string(), name: name(p).and_then(|i| i.name.clone()), owned: amount(p) > 0 }).collect(),
    }).collect();
    let abilities = slot["AbilityNode_RenewalHun"]["AbilityNodes"].as_object().unwrap_or(&empty).iter().map(|(k, v)| AbilityRow {
        node: k.clone(), value: v.as_u64().unwrap_or(0) as u32, cap: ability_cap(k, c), max: if FINAL_NODES.contains(&k.as_str()) { 30 } else { 1 },
    }).collect();
    Ok(SlotView { cycle: c, dust: num(&slot["Player"], "Dust"), days: slot["Player"]["RemainingDays"].as_u64().map(|n| n as u32), gear, goods, flowers, abilities })
}

#[derive(Serialize)]
pub struct Field { name: String, before: Value, after: Value }
#[derive(Serialize)]
pub struct Change { section: String, id: String, name: Option<String>, action: &'static str, fields: Vec<Field> }

pub fn diff(before: &Value, after: &Value, cat: &Catalog) -> Vec<Change> {
    let empty = Map::new();
    let mut out = Vec::new();
    for (sec, kind) in SECTIONS.iter().zip([Kind::Goods, Kind::Weapon, Kind::Phantom, Kind::Accessory, Kind::Medicine]) {
        let (a, b) = (read(before, sec).unwrap_or(&empty), read(after, sec).unwrap_or(&empty));
        let mut push = |id: &str, action, fields| out.push(Change { section: sec.to_string(), id: id.to_owned(), name: catalog_item(cat, kind, id).and_then(|i| i.name.clone()), action, fields });
        for (id, r) in b {
            match a.get(id) {
                None => push(id, "added", fields(&Value::Null, r)),
                Some(o) if o != r => push(id, "changed", fields(o, r)),
                _ => {}
            }
        }
        for id in a.keys().filter(|id| !b.contains_key(*id)) { push(id, "removed", vec![]); }
    }
    for (sec, path) in [("PBZGameSystem", "/PBZGameSystem"), ("Player", "/Player"), ("Abilities", "/AbilityNode_RenewalHun/AbilityNodes")] {
        let null = Value::Null;
        let f = fields(before.pointer(path).unwrap_or(&null), after.pointer(path).unwrap_or(&null));
        if !f.is_empty() { out.push(Change { section: sec.into(), id: String::new(), name: None, action: "changed", fields: f }); }
    }
    out
}
fn fields(a: &Value, b: &Value) -> Vec<Field> {
    let empty = Map::new();
    let (a, b) = (a.as_object().unwrap_or(&empty), b.as_object().unwrap_or(&empty));
    let mut keys: Vec<&String> = b.keys().collect();
    keys.extend(a.keys().filter(|k| !b.contains_key(*k)));
    keys.into_iter().filter(|k| a.get(*k) != b.get(*k)).map(|k| Field { name: k.clone(), before: a.get(k).cloned().unwrap_or_default(), after: b.get(k).cloned().unwrap_or_default() }).collect()
}
