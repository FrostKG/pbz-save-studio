//! Read-only checks against the installed game. Nothing is written to the game
//! or the saves, so they are ignored by default:
//!
//!   cargo test -p pbz-core --release --test real_game -- --ignored --nocapture
//!
//! Set `PBZ_GAME` to the game folder if it cannot be found through Steam.
use pbz_core::{catalog::Game, discover, save::{Save, SaveKey}, version};
use std::{fs, path::PathBuf};

fn game_dir() -> PathBuf {
    std::env::var_os("PBZ_GAME").map(PathBuf::from).or_else(discover::find_game).expect("game not found; set PBZ_GAME")
}

#[test]
#[ignore = "needs the installed game"]
fn every_language_has_item_names() {
    let game = Game::open(&discover::paks(&game_dir())).unwrap();
    let languages = game.languages();
    assert!(!languages.is_empty());
    for language in languages {
        let catalog = game.catalog(&language).unwrap();
        let named = catalog.items.iter().filter(|i| i.name.is_some()).count();
        println!("{language:<8} {named}/{} named", catalog.items.len());
        assert!(named * 2 > catalog.items.len(), "{language}");
    }
}

#[test]
#[ignore = "needs the installed game and a save"]
fn saves_survive_a_rewrite_in_memory() {
    let game = game_dir();
    let saves = discover::saves(&game);
    assert!(!saves.is_empty(), "no save found");
    for path in saves {
        let data = fs::read(&path).unwrap();
        let key = SaveKey::from_exe(&discover::exe(&game), &data).unwrap();
        let mut save = Save::parse(&data, &key).unwrap();
        let before: Vec<String> = (0..save.slots.len()).map(|i| save.text(i, &key).unwrap()).collect();
        for i in 0..save.slots.len() {
            let value = save.json(i, &key).unwrap();
            save.set_json(i, &value, &key).unwrap();
        }
        let again = Save::parse(&save.write(&key).unwrap(), &key).unwrap();
        for (i, text) in before.iter().enumerate() {
            assert_eq!(&again.text(i, &key).unwrap(), text, "{}", save.slots[i].name);
        }
        println!("{} slots unchanged after rewrite", before.len());
    }
}

#[test]
#[ignore = "needs the installed game"]
fn item_pictures_decode() {
    let game = Game::open(&discover::paks(&game_dir())).unwrap();
    let catalog = game.catalog("en-us").unwrap();
    let mut totals = std::collections::BTreeMap::<String, (usize, usize, usize)>::new();
    let mut failures = std::collections::BTreeMap::<String, usize>::new();
    for item in &catalog.items {
        let count = totals.entry(format!("{:?}", item.kind)).or_default();
        count.0 += 1;
        let Some(path) = &item.icon else { continue };
        count.1 += 1;
        match game.picture(path, 96) {
            Ok(_) => count.2 += 1,
            Err(e) => *failures.entry(format!("{e:#}")).or_default() += 1,
        }
    }
    for (kind, (items, with_path, decoded)) in &totals { println!("{kind:<10} items {items} with picture {with_path} decoded {decoded}"); }
    println!("failures: {failures:#?}");
    assert!(totals.values().all(|(_, with_path, decoded)| decoded * 10 >= with_path * 9));
}

/// Fails after a game update: check the editor against the new build, then update `version.rs`.
#[test]
#[ignore = "needs the installed game"]
fn installed_game_is_the_tested_version() {
    let found = version::check(&discover::exe(&game_dir()));
    println!("{found:?}");
    assert!(found.matches);
}
