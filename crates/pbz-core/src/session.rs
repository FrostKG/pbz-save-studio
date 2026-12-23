//! One open save: in-memory drafts, undo history and safe writing.
use crate::{catalog::Catalog, discover, edit::{self, Op, Parts}, save::{Save, SaveKey}};
use anyhow::{anyhow, bail, Context, Result};
use serde::Serialize;
use serde_json::Value;
use sha1::{Digest, Sha1};
use std::{fs, io::Write, path::{Path, PathBuf}, sync::Arc};

const HISTORY: usize = 50;

pub struct Session {
    pub path: PathBuf,
    key: SaveKey,
    disk: Vec<u8>,
    save: Save,
    base: Vec<Arc<Value>>,
    draft: Vec<Arc<Value>>,
    undo: Vec<Vec<Arc<Value>>>,
    redo: Vec<Vec<Arc<Value>>>,
}

#[derive(Serialize)]
pub struct SlotInfo { index: usize, name: String, cycle: u32, time: String, play_seconds: u64, difficulty: u64, finished: bool, changed: bool, current: bool }

#[derive(Serialize)]
pub struct SlotChanges { slot: String, changes: Vec<edit::Change> }

#[derive(Serialize)]
pub struct Backup { pub file: String, pub size: u64 }

impl Session {
    pub fn open(path: &Path, exe: &Path) -> Result<Self> {
        let disk = fs::read(path).with_context(|| path.display().to_string())?;
        let key = SaveKey::from_exe(exe, &disk)?;
        Self::load(path, disk, key)
    }
    pub fn load(path: &Path, disk: Vec<u8>, key: SaveKey) -> Result<Self> {
        let save = Save::parse(&disk, &key)?;
        let base: Vec<_> = (0..save.slots.len()).map(|i| save.json(i, &key).map(Arc::new).with_context(|| save.slots[i].name.clone())).collect::<Result<_>>()?;
        Ok(Self { path: path.to_owned(), key, disk, save, draft: base.clone(), base, undo: vec![], redo: vec![] })
    }

    pub fn slots(&self) -> Vec<SlotInfo> {
        let last = self.save.slots.iter().position(|s| s.name == "__Advanced__").and_then(|i| self.draft[i]["LastContinueSlot"].as_str().map(str::to_owned));
        self.save.slots.iter().enumerate().filter_map(|(index, s)| {
            let v = &self.draft[index];
            let g = v.get("PBZGameSystem")?;
            Some(SlotInfo {
                index, name: s.name.clone(), cycle: edit::cycle(v)?, time: g["DateTimeString"].as_str().unwrap_or("").to_owned(),
                play_seconds: g["HasGameTime"].as_f64().unwrap_or(0.0) as u64, difficulty: g["DifficultModeByte"].as_u64().unwrap_or(0),
                finished: g["bIsFinishGame"].as_bool().unwrap_or(false), changed: self.changed(index), current: last.as_deref() == Some(&s.name),
            })
        }).collect()
    }
    fn changed(&self, i: usize) -> bool { !Arc::ptr_eq(&self.base[i], &self.draft[i]) && self.base[i] != self.draft[i] }
    pub fn dirty(&self) -> bool { (0..self.draft.len()).any(|i| self.changed(i)) }
    pub fn can(&self) -> (bool, bool) { (!self.undo.is_empty(), !self.redo.is_empty()) }
    pub fn slot(&self, i: usize) -> Result<Arc<Value>> { self.draft.get(i).cloned().context("no such slot") }

    fn change(&mut self, slots: &[usize], f: impl Fn(&mut Value) -> Result<()>) -> Result<()> {
        let mut next = self.draft.clone();
        for &i in slots { f(Arc::make_mut(next.get_mut(i).context("no such slot")?))?; }
        if next != self.draft {
            self.undo.push(std::mem::replace(&mut self.draft, next));
            if self.undo.len() > HISTORY { self.undo.remove(0); }
            self.redo.clear();
        }
        Ok(())
    }
    /// Applies all operations to every slot, or nothing at all.
    pub fn apply(&mut self, slots: &[usize], ops: &[Op], cat: &Catalog) -> Result<()> {
        self.change(slots, |v| ops.iter().try_for_each(|op| edit::apply(v, op, cat)))
    }
    pub fn transplant(&mut self, slots: &[usize], src: &Value, parts: Parts, cat: &Catalog) -> Result<()> {
        self.change(slots, |v| edit::transplant(v, src, parts, cat))
    }
    pub fn undo(&mut self) { if let Some(p) = self.undo.pop() { self.redo.push(std::mem::replace(&mut self.draft, p)); } }
    pub fn redo(&mut self) { if let Some(n) = self.redo.pop() { self.undo.push(std::mem::replace(&mut self.draft, n)); } }

    pub fn changes(&self, cat: &Catalog) -> Vec<SlotChanges> {
        (0..self.draft.len()).filter(|i| self.changed(*i))
            .map(|i| SlotChanges { slot: self.save.slots[i].name.clone(), changes: edit::diff(&self.base[i], &self.draft[i], cat) }).collect()
    }

    fn build(&self) -> Result<Vec<u8>> {
        let mut save = Save::parse(&self.disk, &self.key)?;
        for i in 0..self.draft.len() { if self.changed(i) { save.set_json(i, &self.draft[i], &self.key)?; } }
        let bytes = save.write(&self.key)?;
        let again = Save::parse(&bytes, &self.key)?;
        if again.slots.len() != self.save.slots.len() { bail!("@verify_failed"); }
        for i in 0..self.draft.len() {
            if again.slots[i].name != self.save.slots[i].name || again.json(i, &self.key)? != *self.draft[i] { bail!("@verify_failed"); }
        }
        Ok(bytes)
    }

    /// Writes the draft over the open file. Returns the backup's path.
    pub fn commit(&mut self, backups: &Path) -> Result<PathBuf> {
        let bytes = self.build()?;
        let backup = replace(&self.path, &self.disk, &bytes, backups)?;
        *self = Self::load(&self.path, bytes, self.key.clone())?;
        Ok(backup)
    }
    /// Writes the draft to another file. A file that is already there is backed up first.
    pub fn export(&self, to: &Path, backups: &Path) -> Result<()> {
        let bytes = self.build()?;
        if !to.exists() { return swap(to, &bytes); }
        if fs::canonicalize(to)? == fs::canonicalize(&self.path)? { bail!("@export_same"); }
        replace(to, &fs::read(to)?, &bytes, backups)?;
        Ok(())
    }
    /// Backups of a save location, newest first. Works even when the save cannot be opened.
    pub fn list_backups(dir: &Path, save: &Path) -> Vec<Backup> {
        let Ok(list) = fs::read_dir(backup_dir(dir, save)) else { return vec![] };
        let mut out: Vec<Backup> = list.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "sav"))
            .map(|e| Backup { file: e.file_name().to_string_lossy().into_owned(), size: e.metadata().map_or(0, |m| m.len()) }).collect();
        out.sort_by(|a, b| b.file.cmp(&a.file));
        out
    }
    pub fn restore(&mut self, dir: &Path, file: &str) -> Result<()> {
        let bytes = read_backup(dir, &self.path, file)?;
        let next = Self::load(&self.path, bytes.clone(), self.key.clone())?;
        replace(&self.path, &self.disk, &bytes, dir)?;
        *self = next;
        Ok(())
    }
    /// Restores over a save that no longer opens. The damaged file is backed up too.
    pub fn recover(path: &Path, exe: &Path, dir: &Path, file: &str) -> Result<Self> {
        let bytes = read_backup(dir, path, file)?;
        let key = SaveKey::from_exe(exe, &bytes)?;
        let session = Self::load(path, bytes.clone(), key)?;
        if path.exists() { replace(path, &fs::read(path)?, &bytes, dir)?; } else { swap(path, &bytes)?; }
        Ok(session)
    }
}

fn read_backup(dir: &Path, save: &Path, file: &str) -> Result<Vec<u8>> {
    if Path::new(file).file_name().map(|n| n.to_string_lossy()) != Some(file.into()) { bail!("invalid backup name"); }
    Ok(fs::read(backup_dir(dir, save).join(file))?)
}

/// One folder per save location, so two accounts never mix.
fn backup_dir(root: &Path, save: &Path) -> PathBuf {
    let parent = save.parent().and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    // Steam reports its folder with forward slashes, Windows dialogs with backslashes.
    let hash = Sha1::digest(save.to_string_lossy().replace('/', "\\").to_lowercase().as_bytes());
    root.join(format!("{parent}-{:02x}{:02x}{:02x}", hash[0], hash[1], hash[2]))
}

fn replace(path: &Path, expected: &[u8], bytes: &[u8], backups: &Path) -> Result<PathBuf> {
    if discover::game_running() { bail!("@game_running"); }
    if fs::read(path)? != expected { bail!("@changed_on_disk"); }
    let dir = backup_dir(backups, path);
    fs::create_dir_all(&dir).map_err(|_| anyhow!("@data_folder"))?;
    let backup = dir.join(format!("PBZSaveGame_{}.sav", chrono::Local::now().format("%Y%m%d-%H%M%S-%3f")));
    write_new(&backup, expected).map_err(|_| anyhow!("@data_folder"))?;
    if fs::read(&backup)? != expected { bail!("@backup_failed"); }
    swap(path, bytes)?;
    Ok(backup)
}
/// Writes beside the target and renames over it, so a failure never leaves half a file.
fn swap(path: &Path, bytes: &[u8]) -> Result<()> {
    let temp = path.with_extension("sav.tmp");
    let _ = fs::remove_file(&temp);
    write_new(&temp, bytes)?;
    fs::rename(&temp, path)?;
    if fs::read(path)? != bytes { bail!("@written_unverified"); }
    Ok(())
}
fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut f = fs::OpenOptions::new().write(true).create_new(true).open(path).with_context(|| path.display().to_string())?;
    f.write_all(bytes)?;
    f.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{catalog::{Item, Kind}, save::fixture};
    use serde_json::json;

    fn item(kind: Kind, id: &str, name: Option<&str>, base: Option<u32>) -> Item {
        Item { kind, id: id.into(), row: id.into(), name: name.map(str::to_owned), description: String::new(), base_level: base, icon: None }
    }
    fn cat() -> Catalog {
        Catalog { language: "ko".into(), items: vec![
            item(Kind::Weapon, "Tang", Some("흑상"), None), item(Kind::Weapon, "PoJun", Some("파군"), None),
            item(Kind::Weapon, "MoQie", None, None), item(Kind::Weapon, "TangPrologue", Some("흑상"), None),
            item(Kind::Phantom, "Mojian", Some("묵혈무흔"), None), item(Kind::Accessory, "AC_Loot", Some("취보분"), Some(1)),
            item(Kind::Medicine, "KuYe", Some("고엽로"), None), item(Kind::Goods, "Item_001", Some("흑석"), None),
        ] }
    }
    fn slot(cycle: u32) -> Value {
        json!({
            "PBZGameSystem": {"CycleCount": cycle, "DateTimeString": "2026.12.24-01.00.00", "HasGameTime": 3600.5, "DifficultModeByte": 1, "Tiny": 5.5},
            "Inventory": {
                "MainWeapons": ["Tang"],
                "InventoryInfos": {"K_01001": {"CurrentAmount": 1, "MaxAmount": 1, "AcquiredCycle": cycle}, "Item_001": {"CurrentAmount": 3, "MaxAmount": 9, "AcquiredCycle": 0}},
                "MainWeaponInfos": {"Tang": {"AcquiredCycle": cycle, "FirstAcquiredCycle": 0}, "MoQie": {"WeaponLevel": 30, "AcquiredCycle": 0}, "TangPrologue": {"WeaponLevel": 10, "AcquiredCycle": 0}},
                "ShaChiWeaponInfo": {"MoJian": {"ShaChiWeaponLevel": 5, "AcquiredCycle": 0}},
                "AccessoryInfos": {"AC_Loot": {"CurrentLevel": 0, "AcquiredCycle": 0}}, "MedicineInfos": {"Kuye": {"CurrentLevel": 1, "CurrentTime": 2, "AcquiredCycle": 0}}
            },
            "Player": {"Dust": 10, "RemainingDays": 50},
            "AbilityNode_RenewalHun": {"AbilityNodes": {"HeiShi1": 0, "HeiShi8": 0}},
            "Story": {"Keep": [1, 2.50]}
        })
    }
    fn open(dir: &Path, slots: Vec<(&str, Value)>) -> Session {
        let path = dir.join("PBZSaveGame.sav");
        let exe = dir.join("PBZ.exe");
        fs::write(&path, fixture::save(slots.into_iter().map(|(n, v)| (n.to_owned(), v)).collect())).unwrap();
        fs::write(&exe, fixture::exe()).unwrap();
        Session::open(&path, &exe).unwrap()
    }
    fn code(r: Result<()>) -> String { r.unwrap_err().to_string() }

    #[test]
    fn cycle_carries_this_cycles_pickups() {
        let mut v = slot(2);
        edit::apply(&mut v, &Op::SetCycle { value: 10 }, &cat()).unwrap();
        assert_eq!(v["PBZGameSystem"]["CycleCount"], json!(10));
        assert_eq!(v["Inventory"]["InventoryInfos"]["K_01001"]["AcquiredCycle"], json!(10));
        assert_eq!(v["Inventory"]["InventoryInfos"]["Item_001"]["AcquiredCycle"], json!(0));
        edit::apply(&mut v, &Op::SetCycle { value: 0 }, &cat()).unwrap();
        assert_eq!(v["Inventory"]["InventoryInfos"]["K_01001"]["AcquiredCycle"], json!(0));
        assert_eq!(v["Story"], slot(2)["Story"]);
    }

    #[test]
    fn maximum_follows_each_items_cycle_rank() {
        let mut v = slot(10);
        let op = Op::MaxGear { kinds: edit::GEAR.to_vec(), add_missing: true };
        edit::apply(&mut v, &op, &cat()).unwrap();
        let i = &v["Inventory"];
        assert_eq!((&i["MainWeaponInfos"]["Tang"]["WeaponLevel"], &i["MainWeaponInfos"]["Tang"]["ReincarnationCount"]), (&json!(60), &json!(10)));
        assert_eq!((&i["MainWeaponInfos"]["PoJun"]["WeaponLevel"], &i["MainWeaponInfos"]["PoJun"]["ReincarnationCount"]), (&json!(60), &json!(9)));
        assert_eq!(i["ShaChiWeaponInfo"]["MoJian"]["ShaChiWeaponLevel"], json!(60));
        assert!(i["ShaChiWeaponInfo"].get("Mojian").is_none(), "ids match without regard to case");
        assert_eq!(i["AccessoryInfos"]["AC_Loot"]["CurrentLevel"], json!(7));
        assert_eq!(i["MedicineInfos"]["Kuye"]["CurrentLevel"], json!(6));
        assert_eq!(i["MainWeaponInfos"]["MoQie"], slot(10)["Inventory"]["MainWeaponInfos"]["MoQie"]);
        assert_eq!(i["MainWeaponInfos"]["TangPrologue"]["WeaponLevel"], json!(10));

        let mut first = slot(0);
        edit::apply(&mut first, &op, &cat()).unwrap();
        assert_eq!(first["Inventory"]["MainWeaponInfos"]["Tang"]["WeaponLevel"], json!(30));
        assert_eq!(first["Inventory"]["AccessoryInfos"]["AC_Loot"]["CurrentLevel"], json!(1));
    }

    #[test]
    fn refuses_unsafe_edits() {
        let (mut v, c) = (slot(1), cat());
        let mut run = |op| code(edit::apply(&mut v, &op, &c));
        assert_eq!(run(Op::RemoveGear { kind: Kind::Weapon, id: "Tang".into() }), "@equipped");
        assert_eq!(run(Op::SetGear { kind: Kind::Weapon, id: "Tang".into(), level: 60, rank: 1 }), "@level_over_cap");
        assert_eq!(run(Op::AddGear { kind: Kind::Weapon, id: "MoQie".into() }), "@unreleased");
        assert_eq!(run(Op::SetAmount { id: "K_01001".into(), amount: 5 }), "@amount_range");
        assert_eq!(v, slot(1));
    }

    #[test]
    fn abilities_stop_at_the_cycle() {
        let mut v = slot(3);
        edit::apply(&mut v, &Op::MaxAbilities, &cat()).unwrap();
        assert_eq!(v["AbilityNode_RenewalHun"]["AbilityNodes"], json!({"HeiShi1": 1, "HeiShi8": 15}));
    }

    #[test]
    fn transplant_keeps_story_and_marks_own_items_as_current() {
        let (mut dst, mut src) = (slot(0), slot(10));
        for op in [Op::MaxGear { kinds: edit::GEAR.to_vec(), add_missing: true }, Op::MaxAbilities, Op::CompleteFlowers] { edit::apply(&mut src, &op, &cat()).unwrap(); }
        let parts = Parts { cycle: true, gear: true, skills: true, stones: true, flowers: true, dust: true, materials: false };
        edit::transplant(&mut dst, &src, parts, &cat()).unwrap();
        let w = &dst["Inventory"]["MainWeaponInfos"];
        assert_eq!((&w["Tang"]["AcquiredCycle"], &w["Tang"]["ReincarnationCount"]), (&json!(10), &json!(10)));
        assert_eq!((&w["PoJun"]["ReincarnationCount"], &w["PoJun"]["WeaponLevel"]), (&json!(9), &json!(60)));
        assert_eq!(dst["Inventory"]["InventoryInfos"]["K_01001"]["AcquiredCycle"], json!(10));
        assert_eq!(dst["Inventory"]["InventoryInfos"]["FA_1200"]["CurrentAmount"], json!(1));
        assert_eq!(dst["Inventory"]["MedicineInfos"]["Kuye"]["CurrentTime"], json!(2));
        assert_eq!((&dst["Story"], &dst["Inventory"]["MainWeapons"]), (&slot(0)["Story"], &slot(0)["Inventory"]["MainWeapons"]));
    }

    #[test]
    fn saves_backs_up_undoes_and_restores() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = open(dir.path(), vec![("__Advanced__", json!({"LastContinueSlot": "AutoSave0"})), ("AutoSave0", slot(0)), ("ManualSave1", slot(0))]);
        let original = fs::read(&s.path).unwrap();
        let untouched = s.save.slots.iter().map(|x| x.name.clone()).collect::<Vec<_>>();
        s.apply(&[1], &[Op::SetCycle { value: 4 }], &cat()).unwrap();
        assert!(s.dirty());
        s.undo();
        assert!(!s.dirty());
        s.redo();
        assert_eq!(s.changes(&cat()).len(), 1);
        // One failing operation leaves nothing behind.
        assert!(s.apply(&[1, 2], &[Op::SetDust { value: 5 }, Op::RemoveGear { kind: Kind::Weapon, id: "Tang".into() }], &cat()).is_err());
        assert_eq!(s.slot(2).unwrap()["Player"]["Dust"], json!(10));

        let backups = dir.path().join("backups");
        let backup = s.commit(&backups).unwrap();
        assert_eq!(fs::read(&backup).unwrap(), original);
        assert!(!s.dirty());
        assert_eq!(untouched, s.save.slots.iter().map(|x| x.name.clone()).collect::<Vec<_>>());
        assert_eq!(s.slots().iter().map(|x| x.cycle).collect::<Vec<_>>(), [4, 0]);

        let file = Session::list_backups(&backups, &s.path)[0].file.clone();
        s.restore(&backups, &file).unwrap();
        assert_eq!(fs::read(&s.path).unwrap(), original);
        assert_eq!(Session::list_backups(&backups, &s.path).len(), 2);

        s.apply(&[1], &[Op::SetDust { value: 1 }], &cat()).unwrap();
        fs::write(&s.path, b"changed elsewhere").unwrap();
        assert_eq!(s.commit(&backups).unwrap_err().to_string(), "@changed_on_disk");
        assert_eq!(fs::read(&s.path).unwrap(), b"changed elsewhere");
    }

    #[test]
    fn export_never_overwrites_without_a_backup() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = open(dir.path(), vec![("AutoSave0", slot(0))]);
        let backups = dir.path().join("backups");
        let original = fs::read(&s.path).unwrap();
        s.apply(&[0], &[Op::SetDust { value: 5 }], &cat()).unwrap();

        // The open file under another spelling is still the open file.
        let same = dir.path().join(".").join("PBZSAVEGAME.SAV");
        if same.exists() {
            assert_eq!(s.export(&same, &backups).unwrap_err().to_string(), "@export_same");
            assert_eq!(fs::read(&s.path).unwrap(), original);
        }
        let other = dir.path().join("other.sav");
        fs::write(&other, b"someone else's save").unwrap();
        s.export(&other, &backups).unwrap();
        let kept = Session::list_backups(&backups, &other);
        assert_eq!(kept.len(), 1);
        assert_eq!(fs::read(backup_dir(&backups, &other).join(&kept[0].file)).unwrap(), b"someone else's save");
        assert!(Session::load(&other, fs::read(&other).unwrap(), fixture::key()).is_ok());

        let fresh = dir.path().join("fresh.sav");
        s.export(&fresh, &backups).unwrap();
        assert!(fresh.exists() && !fresh.with_extension("sav.tmp").exists());
    }

    #[test]
    fn a_damaged_save_can_be_restored() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = open(dir.path(), vec![("AutoSave0", slot(0))]);
        let (path, exe, backups) = (s.path.clone(), dir.path().join("PBZ.exe"), dir.path().join("backups"));
        let original = fs::read(&path).unwrap();
        s.apply(&[0], &[Op::SetDust { value: 5 }], &cat()).unwrap();
        s.commit(&backups).unwrap();
        fs::write(&path, b"damaged").unwrap();
        assert!(Session::open(&path, &exe).is_err());

        let file = Session::list_backups(&backups, &path)[0].file.clone();
        let s = Session::recover(&path, &exe, &backups, &file).unwrap();
        assert_eq!(fs::read(&s.path).unwrap(), original);
        assert!(Session::list_backups(&backups, &path).iter().any(|b| fs::read(backup_dir(&backups, &path).join(&b.file)).unwrap() == b"damaged"));
        assert!(Session::recover(&path, &exe, &backups, "../x.sav").is_err());
    }

    #[test]
    fn nothing_is_written_without_a_place_for_the_backup() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = open(dir.path(), vec![("AutoSave0", slot(0))]);
        let original = fs::read(&s.path).unwrap();
        // A file where the folder should be stands in for a folder that cannot be written.
        let blocked = dir.path().join("backups");
        fs::write(&blocked, b"").unwrap();
        s.apply(&[0], &[Op::SetDust { value: 5 }], &cat()).unwrap();
        assert_eq!(s.commit(&blocked).unwrap_err().to_string(), "@data_folder");
        assert_eq!(fs::read(&s.path).unwrap(), original);
        assert!(s.dirty());
    }

    #[test]
    fn one_backup_folder_however_the_path_is_written() {
        let root = Path::new("backups");
        assert_eq!(backup_dir(root, Path::new("c:/games\\Steam/1/PBZSaveGame.sav")), backup_dir(root, Path::new("C:\\Games\\steam\\1\\PBZSaveGame.sav")));
    }

    #[test]
    fn transplant_without_the_playthrough_stays_within_it() {
        let (mut dst, mut src) = (slot(0), slot(10));
        for op in [Op::MaxGear { kinds: edit::GEAR.to_vec(), add_missing: true }, Op::MaxAbilities] { edit::apply(&mut src, &op, &cat()).unwrap(); }
        src["Player"].as_object_mut().unwrap().shift_remove("Dust");
        dst["AbilityNode_RenewalHun"]["AbilityNodes"]["HeiShi1"] = json!(1);
        src["AbilityNode_RenewalHun"]["AbilityNodes"]["HeiShi1"] = json!(0);
        let parts = Parts { cycle: false, gear: true, skills: true, stones: false, flowers: false, dust: true, materials: false };
        edit::transplant(&mut dst, &src, parts, &cat()).unwrap();
        let w = &dst["Inventory"]["MainWeaponInfos"];
        assert_eq!((&w["Tang"]["WeaponLevel"], w["Tang"].get("ReincarnationCount")), (&json!(30), None));
        assert_eq!((&w["PoJun"]["WeaponLevel"], w["PoJun"].get("ReincarnationCount")), (&json!(30), None));
        assert_eq!(dst["AbilityNode_RenewalHun"]["AbilityNodes"], json!({"HeiShi1": 1, "HeiShi8": 0}));
        assert_eq!(dst["Player"]["Dust"], json!(10));
    }

    #[test]
    fn detects_damage() {
        let dir = tempfile::tempdir().unwrap();
        let s = open(dir.path(), vec![("AutoSave0", slot(0))]);
        let mut bytes = fs::read(&s.path).unwrap();
        *bytes.last_mut().unwrap() ^= 1;
        assert!(Session::load(&s.path, bytes, fixture::key()).is_err());
    }
}
