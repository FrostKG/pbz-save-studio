//! The calls the window makes. Messages starting with `@` are codes the UI translates.
use crate::{catalog::{Catalog, Game, Kind}, discover, edit::{self, Op, Parts}, language, session::Session, version::{self, GameVersion}};
use anyhow::{bail, Context, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::HashMap, fs, panic::{catch_unwind, AssertUnwindSafe}, path::{Path, PathBuf}};

const ICON_SIDE: u32 = 512;

#[derive(Default, Clone, Serialize, Deserialize)]
#[serde(default)]
struct Settings { game: Option<PathBuf>, language: String }

pub struct Studio {
    data: PathBuf,
    settings: Settings,
    /// OS locale, used until the user picks a language.
    locale: String,
    languages: Vec<String>,
    catalog: Catalog,
    resources: Option<Game>,
    /// Picture per game package; `None` remembers one that could not be read.
    pictures: HashMap<String, Option<String>>,
    warning: Option<String>,
    version: Option<GameVersion>,
    session: Option<Session>,
    source: Option<Session>,
}

#[derive(Deserialize)] struct PathArg { path: PathBuf }
#[derive(Deserialize)] struct Text { value: String }
#[derive(Deserialize)] struct BackupArg { #[serde(default)] path: Option<PathBuf> }
#[derive(Deserialize)] struct RecoverArg { path: PathBuf, value: String }
#[derive(Deserialize)] struct Index { index: usize }
#[derive(Deserialize)] struct Locale { #[serde(default)] locale: String }
#[derive(Deserialize)] struct IconArg { kind: Kind, ids: Vec<String> }
#[derive(Deserialize)] struct EditArg { slots: Vec<usize>, ops: Vec<Op> }
#[derive(Deserialize)] struct TransplantArg { slots: Vec<usize>, external: bool, source: usize, parts: Parts }

fn arg<T: DeserializeOwned>(v: Value) -> Result<T> { Ok(serde_json::from_value(v)?) }

impl Studio {
    /// `data` is the app's own folder for settings and backups.
    pub fn new(data: PathBuf) -> Self {
        let settings: Settings = fs::read(data.join("settings.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Self { data, settings, locale: String::new(), languages: vec![], catalog: Catalog::default(), resources: None, pictures: HashMap::new(), warning: None, version: None, session: None, source: None }
    }
    fn store(&self) -> Result<()> {
        let bytes = serde_json::to_vec_pretty(&self.settings)?;
        fs::create_dir_all(&self.data).and_then(|()| fs::write(self.data.join("settings.json"), bytes)).map_err(|_| anyhow::anyhow!("@data_folder"))
    }
    fn game(&self) -> Result<&Path> { self.settings.game.as_deref().context("@need_game") }

    /// Item names are optional: a new game build must not lock the user out of the save.
    fn load_catalog(&mut self) {
        self.catalog = Catalog::default();
        self.languages.clear();
        self.resources = None;
        self.warning = None;
        self.version = self.settings.game.as_deref().map(|g| version::check(&discover::exe(g)));
        #[cfg(feature = "dev")]
        if let Ok(list) = std::env::var("PBZ_DEV_CATALOGS") {
            self.languages = list.split(',').map(|p| Path::new(p).file_stem().unwrap().to_string_lossy().into_owned()).collect();
            let i = self.languages.iter().position(|l| *l == self.settings.language).unwrap_or(0);
            self.settings.language = self.languages[i].clone();
            self.catalog = serde_json::from_slice(&fs::read(list.split(',').nth(i).unwrap()).unwrap()).unwrap();
            return;
        }
        let Some(game) = self.settings.game.clone() else { return };
        // The readers parse a format the game may change, so even a panic becomes a warning.
        let result = catch_unwind(AssertUnwindSafe(|| Game::open(&discover::paks(&game)).and_then(|g| {
            self.languages = g.languages();
            let cat = g.catalog(language::best(self.wanted(), &self.languages).context("no languages")?)?;
            self.resources = Some(g);
            Ok(cat)
        }))).unwrap_or_else(|_| Err(anyhow::anyhow!("could not read the game data")));
        match result { Ok(c) => self.catalog = c, Err(e) => self.warning = Some(format!("{e:#}")) }
    }
    fn wanted(&self) -> &str { if self.settings.language.is_empty() { &self.locale } else { &self.settings.language } }
    /// The language in use: a game language once the game is read, otherwise the preference.
    fn language(&self) -> &str { language::best(self.wanted(), &self.languages).unwrap_or(self.wanted()) }

    fn icons(&mut self, kind: Kind, ids: &[String]) -> Value {
        let mut out = serde_json::Map::new();
        let Some(game) = &self.resources else { return Value::Object(out) };
        let paths: HashMap<String, &str> = self.catalog.items.iter().filter(|i| i.kind == kind)
            .filter_map(|i| Some((i.id.to_lowercase(), i.icon.as_deref()?))).collect();
        for id in ids {
            let Some(path) = paths.get(&id.to_lowercase()) else { continue };
            let picture = self.pictures.entry((*path).to_owned()).or_insert_with(|| catch_unwind(AssertUnwindSafe(|| game.picture(path, ICON_SIDE).ok())).unwrap_or_default());
            if let Some(url) = picture { out.insert(id.clone(), Value::String(url.clone())); }
        }
        Value::Object(out)
    }

    fn status(&self) -> Value {
        let saves = self.settings.game.as_deref().map(discover::saves).unwrap_or_default();
        json!({ "game": self.settings.game, "backups": self.data.join("backups"), "languages": self.languages, "language": self.language(), "warning": self.warning, "version": self.version, "saves": saves, "save": self.save_view(self.session.as_ref()) })
    }
    fn save_view(&self, s: Option<&Session>) -> Value {
        s.map_or(Value::Null, |s| { let (undo, redo) = s.can(); json!({ "path": s.path, "slots": s.slots(), "dirty": s.dirty(), "undo": undo, "redo": redo }) })
    }
    fn current(&mut self) -> Result<&mut Session> { self.session.as_mut().context("@no_save") }

    pub fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        let backups = self.data.join("backups");
        match method {
            "init" => {
                self.locale = arg::<Locale>(params).map(|l| l.locale).unwrap_or_default();
                if !self.settings.game.as_deref().is_some_and(discover::is_game) { self.settings.game = discover::find_game(); }
                self.load_catalog();
                Ok(self.status())
            }
            "status" => Ok(self.status()),
            "set_game" => {
                let game = discover::game_root(&arg::<PathArg>(params)?.path).context("@not_game")?;
                self.settings.game = Some(game);
                self.pictures.clear();
                self.load_catalog();
                self.store()?;
                Ok(self.status())
            }
            "set_language" => { self.settings.language = arg::<Text>(params)?.value; self.load_catalog(); self.store()?; Ok(self.status()) }
            "icons" => { let a: IconArg = arg(params)?; Ok(self.icons(a.kind, &a.ids)) }
            "open" => {
                let s = Session::open(&arg::<PathArg>(params)?.path, &discover::exe(self.game()?))?;
                self.session = Some(s);
                Ok(self.save_view(self.session.as_ref()))
            }
            "open_source" => {
                let s = Session::open(&arg::<PathArg>(params)?.path, &discover::exe(self.game()?))?;
                self.source = Some(s);
                Ok(self.save_view(self.source.as_ref()))
            }
            "slot" => { let i = arg::<Index>(params)?.index; let v = self.current()?.slot(i)?; Ok(serde_json::to_value(edit::view(&v, &self.catalog)?)?) }
            "edit" => {
                let a: EditArg = arg(params)?;
                self.session.as_mut().context("@no_save")?.apply(&a.slots, &a.ops, &self.catalog)?;
                Ok(self.save_view(self.session.as_ref()))
            }
            "transplant" => {
                let a: TransplantArg = arg(params)?;
                let from = if a.external { self.source.as_ref().context("@no_source")? } else { self.session.as_ref().context("@no_save")? };
                let src = from.slot(a.source)?;
                self.session.as_mut().context("@no_save")?.transplant(&a.slots, &src, a.parts, &self.catalog)?;
                Ok(self.save_view(self.session.as_ref()))
            }
            "undo" => { self.current()?.undo(); Ok(self.save_view(self.session.as_ref())) }
            "redo" => { self.current()?.redo(); Ok(self.save_view(self.session.as_ref())) }
            "changes" => Ok(serde_json::to_value(self.session.as_ref().context("@no_save")?.changes(&self.catalog))?),
            "commit" => { let backup = self.current()?.commit(&backups)?; Ok(json!({ "backup": backup, "save": self.save_view(self.session.as_ref()) })) }
            "export" => { let to = arg::<PathArg>(params)?.path; self.current()?.export(&to, &backups)?; Ok(Value::Null) }
            "backups" => {
                // With a path the save does not have to open: it may be damaged.
                let path = match arg::<Option<BackupArg>>(params)?.and_then(|a| a.path) { Some(p) => p, None => self.current()?.path.clone() };
                Ok(serde_json::to_value(Session::list_backups(&backups, &path))?)
            }
            "recover" => {
                let a: RecoverArg = arg(params)?;
                self.session = Some(Session::recover(&a.path, &discover::exe(self.game()?), &backups, &a.value)?);
                Ok(self.save_view(self.session.as_ref()))
            }
            "restore" => { let f = arg::<Text>(params)?.value; self.current()?.restore(&backups, &f)?; Ok(self.save_view(self.session.as_ref())) }
            _ => bail!("unknown call {method}"),
        }
    }
}
