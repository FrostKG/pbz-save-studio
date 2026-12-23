# PBZ Save Studio

[English](README.md) | [한국어](README.ko.md) | [日本語](README.ja.md) | [简体中文](README.zh-Hans.md) | **繁體中文**

### 保留目前進度，直接進入下一週目。

想跳過週目，通常要下載別人的 100% 存檔，再從頭開始新週目。PBZ Save Studio 直接修改**你自己的存檔，就在你目前的進度上**。只要選擇週目，劇情、地圖和道具都維持不變，可以接著玩。

![將一週目存檔改為五週目，並把武器強化到該週目上限的畫面](docs/images/zh-hant-weapons.jpg)

| | 下載 100% 存檔 | PBZ Save Studio |
| --- | --- | --- |
| 誰的進度 | 別人的 | 自己的 |
| 從哪裡繼續 | 新週目的開頭 | 目前所在的位置 |
| 週目 | 由檔案決定 | 可選 1 到 100 週目 |
| 裝備和技能 | 與檔案相同 | 只改你選擇的內容 |
| 原本的存檔 | 需自行備份 | 每次儲存時自動備份 |

- **免安裝，只有一個檔案。** 執行 `PBZ-Save-Studio.exe`，它會透過 Steam 尋找遊戲和存檔。
- **裝備與週目相配。** 一鍵將已有裝備提升到所選週目允許的上限。
- **確認後才儲存。** 儲存之前會列出所有變更。

![儲存前檢視全部變更的畫面](docs/images/zh-hant-changes.jpg)

![以遊戲內圖片顯示飾品的畫面](docs/images/zh-hant-accessories.jpg)

適用於《影之刃零》（Phantom Blade Zero，Steam，Windows）的存檔編輯器。這是非官方粉絲專案，與遊戲的開發商和發行商無關。

**已驗證的遊戲版本：1.0304629**（Steam，組建 `CL-304629`）。如果與已安裝的遊戲版本不同，應用程式會提醒你。其他版本或許也能使用，但請自行保留一份存檔副本。

## 功能

- 變更週目，並將該週目獲得的物品一併轉入。敵人也會隨週目變強。
- 修改、新增、刪除武器、影之武裝、飾品和藥瓶，或強化到週目允許的上限
- 修改能力修行、黑石、殺氣琥珀、升級材料、意識塵埃和大型記憶之花
- 將相同的修改一次套用到多個欄位
- 從其他欄位或存檔檔案轉入所選內容（實驗功能）
- 復原、重做、自動備份和還原
- 道具名稱和圖片從已安裝的遊戲中讀取，支援遊戲提供的所有語言。應用程式文字支援繁體中文、簡體中文、英文、日文和韓文，其他語言以英文顯示。

任務、地圖和首領紀錄無法修改。

## 修改之前

- 請關閉遊戲。遊戲執行時不會儲存。
- 儲存或匯出到既有檔案時，都會先備份。即便如此，也請自行保留一份副本。
- 如果存檔無法開啟，請重新選擇該存檔，然後按「從備份還原」。
- 如果遊戲又恢復成舊存檔，請檢查 Steam 雲端的設定。
- 使用風險由使用者自行承擔。

## 下載

從[最新版本](../../releases/latest)下載 `PBZ-Save-Studio.exe` 並執行。不必安裝，也沒有需要放在一起的其他檔案。

程式沒有程式碼簽章，因此可能會出現「Windows 已保護您的電腦」的提示。請將發行說明中的 SHA-256 與 `Get-FileHash PBZ-Save-Studio.exe` 的結果進行比較，然後依序按「其他資訊」和「仍要執行」，也可以依照下面的方法自行建置。

程式使用 WebView2 執行階段。Windows 11 已內建，大多數 Windows 10 電腦也已安裝。如果視窗沒有開啟，請從 [Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/) 安裝。

## 建置

所需環境：Windows 10 或 11、[Rust](https://rustup.rs)（MSVC）、Visual Studio Build Tools 的 C++ 工具、[Node.js](https://nodejs.org) 22.12 或更新版本，以及 WebView2（Windows 11 內建）。

```powershell
cd app
npm install
npm run release
```

產生的程式是 `target/release/PBZ-Save-Studio.exe`，最後會顯示其 SHA-256。應用程式中顯示的授權文字也會一併更新。開發時請使用 `npm run tauri dev`。

## 測試

```powershell
cargo test --workspace
```

這些測試使用虛構資料。如需同時用已安裝的遊戲進行檢查（唯讀，不會寫入任何內容）：

```powershell
cargo test -p pbz-core --release --test real_game -- --ignored --nocapture
```

遊戲更新後，`installed_game_is_the_tested_version` 會故意失敗。請先在新版本上驗證編輯器，再更新 `crates/pbz-core/src/version.rs` 和各語言的 README。

如果找不到遊戲，請將 `PBZ_GAME` 設為遊戲資料夾。如需在一般瀏覽器中調整介面，請在儲存庫根目錄執行 `cargo run -p pbz-core --features dev --example bridge -- serve <資料夾>`，並在 `app` 中執行 `npm run dev`。該服務也能寫入真實存檔，用完後請關閉。

## 目錄結構

| 路徑 | 內容 |
| --- | --- |
| `crates/pbz-core` | 讀取存檔和遊戲資源、編輯規則、儲存、備份 |
| `app/src` | 介面（Svelte 5、TypeScript），文字位於 `lib/i18n.ts` |
| `app/src-tauri` | 桌面視窗（Tauri 2） |

設計說明和編輯規則請見 [PLAN.md](PLAN.md)（韓文）。

## 儲存位置

設定和備份位於 `PBZ-Save-Studio-data` 資料夾，由應用程式在 `PBZ-Save-Studio.exe` 旁邊建立。移動程式時請將該資料夾一起移動。備份不會自動刪除。

請將程式放在可以寫入的資料夾中，例如「文件」。在 `Program Files` 等受保護的資料夾中無法建立備份，因此不會儲存。

WebView2 的快取另外存放在 `%LOCALAPPDATA%\studio.pbz.save`。其中沒有存檔或備份，可以刪除。

## 如何處理你的檔案

- 程式不包含存檔金鑰。金鑰從你自己的 `PBZ.exe` 中尋找，並用存檔進行驗證。
- 應用程式不包含遊戲的文字和圖片，而是在執行時從已安裝的遊戲中讀取。本文截圖中的遊戲內容歸其權利人所有。
- 未修改的欄位會保留原本的加密位元組。

## 參與貢獻

歡迎提交 Issue 和 Pull Request。請勿附上存檔或遊戲檔案，只需說明重現步驟和顯示的提示訊息。如需新增應用程式語言，請在 `app/src/lib/i18n.ts` 中新增詞典。

## 授權

[MIT](LICENSE)。第三方元件的聲明請見 [THIRD_PARTY.md](THIRD_PARTY.md)。
