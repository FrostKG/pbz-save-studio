# Third-party components

## Save format

The save container layout, the way the key is found in `PBZ.exe`, and saving with uncompressed Oodle blocks were published earlier by these projects. `save.rs` and `oodle.rs` in `crates/pbz-core` follow their findings.

- PBZ-Editor: https://github.com/qry6868/PBZ-Editor (MIT, notice below)
- pbzero: https://github.com/idedit/pbzero
- pbz-save-editing-guide: https://github.com/Duucking/pbz-save-editing-guide (MIT)

## PBZ-Editor

Source: https://github.com/qry6868/PBZ-Editor

The Pak, IoStore, locres and item-table readers in `crates/pbz-core` are Rust ports of its Python code. The archive key constant in `reader.rs` also comes from it.

```
MIT License

Copyright (c) 2026 PBZ Editor contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## oozextract

Source: https://github.com/lvlvllvlvllvlvl/oozextract (MIT). Used as a crate for Oodle decompression.

## Tauri, Svelte and fonts

Tauri (MIT or Apache-2.0), Svelte (MIT), IBM Plex Sans KR and Sofia Sans Extra Condensed (SIL Open Font License 1.1, through Fontsource), Phosphor Icons (MIT).
Pictures are decoded with texture2ddecoder (MIT or Apache-2.0) and re-encoded with png (MIT or Apache-2.0).

The full licence texts of every bundled component are in `app/src/licenses.txt` and in the app under "About".
