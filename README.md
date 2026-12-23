# PBZ Save Studio

**English** | [한국어](README.ko.md) | [日本語](README.ja.md) | [简体中文](README.zh-Hans.md) | [繁體中文](README.zh-Hant.md)

### New Game Plus, right where you are.

The usual way to skip ahead is to download someone else's 100% save and start New Game Plus from it. PBZ Save Studio changes **your own save, at the point you have reached**. Pick a playthrough and carry on with your story, map and items as they are.

![Moving a first playthrough to the fifth, with weapons raised to match](docs/images/en-weapons.jpg)

| | Downloaded 100% save | PBZ Save Studio |
| --- | --- | --- |
| Whose progress | Someone else's | Yours |
| Where you continue | From the start of New Game Plus | From where you are now |
| Playthrough | What the file offers | Any from 1 to 100 |
| Gear and skills | As the file has them | Only what you choose to change |
| Your original save | Yours to back up | Backed up on every save |

- **One file, no installation.** Run `PBZ-Save-Studio.exe`. It finds the game and your saves through Steam.
- **Gear that fits the playthrough.** Raise everything you own to what the chosen playthrough allows, in one click.
- **Nothing is written until you have seen it.** Every change is listed before you save.

![Every change is listed before saving](docs/images/en-changes.jpg)

![Accessories with their in-game pictures](docs/images/en-accessories.jpg)

A desktop save editor for **Phantom Blade Zero** (Steam, Windows). This is an unofficial fan project, not affiliated with or endorsed by the game's developer or publisher.

**Checked with game version 1.0304629** (Steam, build `CL-304629`). The app compares this with your installed game and warns you when they differ. Other versions may work, but keep your own copy of the save.

## Features

- Changes the playthrough and carries the items picked up in it along. Enemies scale with it too.
- Edits weapon, Phantom Edge, accessory and medicine levels; adds, removes or maxes them up to what each playthrough allows
- Edits Ability Training, Blackstones, Sha-Chi Amber, upgrade materials, Remnant Dust and the large Memory Flowers
- Applies the same edits to several slots at once
- Copies chosen parts from another slot or save file (experimental)
- Undo and redo, automatic backups and restore
- Item names and pictures are read from your own game, in every language it ships with. App text is available in Korean, English, Japanese, and Simplified and Traditional Chinese; other languages show it in English.

Quests, maps and boss records cannot be edited.

## Before you edit

- Close the game. The app refuses to save while it is running.
- Every save is backed up before it is overwritten, also when you export onto an existing file. Keep your own copy as well.
- If a save no longer opens, choose it again and use "Restore from a backup".
- Turn off or check Steam Cloud if the game brings back an older save.
- You use this at your own risk.

## Download

Get `PBZ-Save-Studio.exe` from the [latest release](../../releases/latest) and run it. There is nothing to install and no other file to keep beside it.

The program is not code-signed, so Windows may say it protected your PC. Compare the SHA-256 in the release notes with `Get-FileHash PBZ-Save-Studio.exe`, then choose "More info" and "Run anyway", or build it yourself as described below.

It uses the WebView2 runtime, which is part of Windows 11 and present on most Windows 10 PCs. If the window does not open, install it from [Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/).

## Build

Requirements: Windows 10 or 11, [Rust](https://rustup.rs) (MSVC toolchain), the C++ tools from Visual Studio Build Tools, [Node.js](https://nodejs.org) 22.12 or newer, and WebView2 (included in Windows 11).

```powershell
cd app
npm install
npm run release
```

The program is `target/release/PBZ-Save-Studio.exe`, and its SHA-256 is printed at the end. The build also refreshes the licence texts shown in the app. For development use `npm run tauri dev`.

## Test

```powershell
cargo test --workspace
```

These tests use made-up data. To also check against your installed game (read-only, nothing is written):

```powershell
cargo test -p pbz-core --release --test real_game -- --ignored --nocapture
```

After a game update, `installed_game_is_the_tested_version` fails on purpose. Check the editor against the new build, then update `crates/pbz-core/src/version.rs` and the readme in each language.

Set `PBZ_GAME` to the game folder if it is not found. To work on the interface in a normal browser, run `cargo run -p pbz-core --features dev --example bridge -- serve <data folder>` in the repository root and `npm run dev` in `app`. The bridge can write to real saves, so stop it when you are done.

## Layout

| Path | Contents |
| --- | --- |
| `crates/pbz-core` | Save and game-resource reading, edit rules, writing, backups |
| `app/src` | Interface (Svelte 5, TypeScript). Text is in `lib/i18n.ts` |
| `app/src-tauri` | Desktop window (Tauri 2) |

The design notes and edit rules are in [PLAN.md](PLAN.md) (Korean).

## Where things are stored

Settings and backups are in `PBZ-Save-Studio-data`, a folder the app creates beside `PBZ-Save-Studio.exe`. Keep the two together when you move the program. Backups are never deleted automatically.

Keep the program in a folder you can write to, such as Documents. In a protected folder such as `Program Files` it cannot make a backup, so it will not save.

WebView2 keeps its own cache in `%LOCALAPPDATA%\studio.pbz.save`. It holds no saves or backups and can be deleted.

## How it treats your files

- The save key is not included. It is found in your own `PBZ.exe` and checked against your save.
- The app contains no game text or pictures. It reads them from your installation while it runs. Game content visible in the screenshots here belongs to its owners.
- Slots you did not edit keep their original encrypted bytes.

## Contributing

Issues and pull requests are welcome. Never attach save files or game files; describe the steps and the message shown. To add an app language, add a dictionary to `app/src/lib/i18n.ts`.

## License

[MIT](LICENSE). Third-party notices are in [THIRD_PARTY.md](THIRD_PARTY.md).
