# PBZ Save Studio

[English](README.md) | [한국어](README.ko.md) | [日本語](README.ja.md) | **简体中文** | [繁體中文](README.zh-Hant.md)

### 保留当前进度，直接进入下一周目。

想跳过周目，通常要下载别人的 100% 存档，再从头开始新周目。PBZ Save Studio 直接修改**你自己的存档，就在你当前的进度上**。只需选择周目，剧情、地图和道具都保持不变，可以接着玩。

![将一周目存档改为五周目，并把武器强化到该周目上限的界面](docs/images/zh-hans-weapons.jpg)

| | 下载 100% 存档 | PBZ Save Studio |
| --- | --- | --- |
| 谁的进度 | 别人的 | 自己的 |
| 从哪里继续 | 新周目的开头 | 当前所在的位置 |
| 周目 | 由文件决定 | 可选 1 到 100 周目 |
| 装备和技能 | 与文件相同 | 只改你选择的内容 |
| 原来的存档 | 需自行备份 | 每次保存时自动备份 |

- **无需安装，只有一个文件。** 运行 `PBZ-Save-Studio.exe`，它会通过 Steam 查找游戏和存档。
- **装备与周目相配。** 一键将已有装备提升到所选周目允许的上限。
- **确认后才保存。** 保存之前会列出所有更改。

![保存前查看全部更改的界面](docs/images/zh-hans-changes.jpg)

![以游戏内图片显示饰品的界面](docs/images/zh-hans-accessories.jpg)

适用于《影之刃零》（Phantom Blade Zero，Steam，Windows）的存档编辑器。这是非官方粉丝项目，与游戏的开发商和发行商无关。

**已验证的游戏版本：1.0304629**（Steam，构建 `CL-304629`）。如果与已安装的游戏版本不同，应用会提醒你。其他版本或许也能使用，但请自行保留一份存档副本。

## 功能

- 更改周目，并将该周目获得的物品一并转入。敌人也会随周目变强。
- 修改、添加、删除武器、影之武装、饰品和药瓶，或强化到周目允许的上限
- 修改能力修行、黑石、杀气琥珀、升级材料、意识尘埃和大型记忆之花
- 将相同的修改一次应用到多个栏位
- 从其他栏位或存档文件转入所选内容（实验功能）
- 撤销、重做、自动备份和恢复
- 道具名称和图片从已安装的游戏中读取，支持游戏提供的所有语言。应用文字支持简体中文、繁体中文、英语、日语和韩语，其他语言以英文显示。

任务、地图和首领记录无法修改。

## 修改之前

- 请关闭游戏。游戏运行时不会保存。
- 保存或导出到已有文件时，都会先备份。即便如此，也请自行保留一份副本。
- 如果存档无法打开，请重新选择该存档，然后点击“从备份恢复”。
- 如果游戏又恢复成旧存档，请检查 Steam 云的设置。
- 使用风险由用户自行承担。

## 下载

从[最新版本](../../releases/latest)下载 `PBZ-Save-Studio.exe` 并运行。无需安装，也没有需要放在一起的其他文件。

程序没有代码签名，因此可能会出现“Windows 已保护你的电脑”的提示。请将发布说明中的 SHA-256 与 `Get-FileHash PBZ-Save-Studio.exe` 的结果进行比较，然后依次点击“更多信息”和“仍要运行”，也可以按照下面的方法自行构建。

程序使用 WebView2 运行时。Windows 11 已自带，大多数 Windows 10 电脑也已安装。如果窗口没有打开，请从 [Microsoft](https://developer.microsoft.com/microsoft-edge/webview2/) 安装。

## 构建

所需环境：Windows 10 或 11、[Rust](https://rustup.rs)（MSVC）、Visual Studio Build Tools 的 C++ 工具、[Node.js](https://nodejs.org) 22.12 或更高版本，以及 WebView2（Windows 11 自带）。

```powershell
cd app
npm install
npm run release
```

生成的程序是 `target/release/PBZ-Save-Studio.exe`，最后会显示其 SHA-256。应用中显示的许可文本也会一并更新。开发时请使用 `npm run tauri dev`。

## 测试

```powershell
cargo test --workspace
```

这些测试使用虚构数据。如需同时用已安装的游戏进行检查（只读，不会写入任何内容）：

```powershell
cargo test -p pbz-core --release --test real_game -- --ignored --nocapture
```

游戏更新后，`installed_game_is_the_tested_version` 会故意失败。请先在新版本上验证编辑器，再更新 `crates/pbz-core/src/version.rs` 和各语言的 README。

如果找不到游戏，请将 `PBZ_GAME` 设为游戏文件夹。如需在普通浏览器中调整界面，请在仓库根目录运行 `cargo run -p pbz-core --features dev --example bridge -- serve <数据文件夹>`，并在 `app` 中运行 `npm run dev`。该服务也能写入真实存档，用完后请关闭。

## 目录结构

| 路径 | 内容 |
| --- | --- |
| `crates/pbz-core` | 读取存档和游戏资源、编辑规则、保存、备份 |
| `app/src` | 界面（Svelte 5、TypeScript），文字位于 `lib/i18n.ts` |
| `app/src-tauri` | 桌面窗口（Tauri 2） |

设计说明和编辑规则见 [PLAN.md](PLAN.md)（韩语）。

## 保存位置

设置和备份位于 `PBZ-Save-Studio-data` 文件夹，由应用在 `PBZ-Save-Studio.exe` 旁边创建。移动程序时请将该文件夹一起移动。备份不会自动删除。

请将程序放在可以写入的文件夹中，例如“文档”。在 `Program Files` 等受保护的文件夹中无法创建备份，因此不会保存。

WebView2 的缓存单独存放在 `%LOCALAPPDATA%\studio.pbz.save`。其中没有存档或备份，可以删除。

## 如何处理你的文件

- 程序不包含存档密钥。密钥从你自己的 `PBZ.exe` 中查找，并用存档进行验证。
- 应用不包含游戏的文字和图片，而是在运行时从已安装的游戏中读取。本文截图中的游戏内容归其权利人所有。
- 未修改的栏位会保留原来的加密字节。

## 参与贡献

欢迎提交 Issue 和 Pull Request。请勿附上存档或游戏文件，只需说明重现步骤和显示的提示信息。如需添加应用语言，请在 `app/src/lib/i18n.ts` 中添加词典。

## 许可证

[MIT](LICENSE)。第三方组件的声明见 [THIRD_PARTY.md](THIRD_PARTY.md)。
