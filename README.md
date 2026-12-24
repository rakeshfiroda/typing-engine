# typing-engine

Scores typing tests for Indian government exams. Original code: it contains no
TypingSathi source, passages or assets.

| Crate | What it is |
|---|---|
| `crates/core` | The scoring library |
| `crates/cli` | `typing-engine` command |
| `crates/wasm` | JavaScript/TypeScript bindings |

## Use

```bash
cargo run --release -p typing-engine-cli -- score passage.txt typed.txt --exam rrb-ntpc --seconds 600
```

Add `--json` for the full word-by-word report. To define your own exam, save
`typing-engine profile ssc-cgl`, edit it, and pass it with `--profile`.

For the web (`cargo install wasm-bindgen-cli --version 0.2.130 --locked` first):

```bash
cargo build --release -p typing-engine-wasm --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/release/typing_engine_wasm.wasm --target web --out-dir pkg
```

```js
import init, { profile, score } from "./pkg/typing_engine_wasm.js";
await init();
const report = score(passage, typed, 600, profile("rrb_ntpc", "english"));
```

## How it scores

1. Text is split into words. Curly quotes, long dashes, invisible characters
   and Unicode composition never count as errors.
2. Dynamic programming finds the alignment with the lowest total penalty.
   Ties go to the closest-looking words.
3. Each slip is full, half or ignored, as the exam profile says. One word
   costs at most one mistake.
4. `net = (strokes / 5 - words_per_error * (errors - forgiven)) / minutes`,
   with exact time.

Error percentage is mistakes divided by passage words reached.

## Check before relying on verdicts

- **Preset numbers come from public write-ups, not official notifications.**
  The DSSSB 5-word penalty is disputed; it was 2 before.
- SSC CGL has no pass mark set. Set `max_error_percent` for your post.
- Kruti Dev and DevLys need `script: legacy_font` (`--legacy-font`). Different
  key sequences that draw the same letter are counted as different.
- An unfinished last word counts as an incomplete word.
- Keystrokes are the typed characters unless you pass your own count.
- Text is limited to 64 million word pairs (8,000 x 8,000 words).

## Typing screen

`apps/web` is a Svelte app on the WebAssembly engine: exam choice, timed test
and marked results. It needs Node 22+ and wasm-bindgen-cli (see above).

```bash
cd apps/web && npm install && npm run wasm && npm run dev
```

`npm run build` writes one file, `dist/index.html`, that also opens offline.
`npm test` and `npm run check` run the tests and type checks.

- Backspace rules live in `src/lib/exams.ts` and, like the presets, come from
  public guides, not official notices.
- Hindi keyboards: Inscript, Remington GAIL, Kruti Dev 010 (with Alt codes) or
  the device's own. All of them produce Unicode text; no Kruti Dev font is
  used. They need a physical keyboard. DevLys and Remington CBI are not included.
- Kruti Dev attempts count the font's keystrokes, not Unicode characters. Tests
  check both typewriter layouts against an independent Kruti Dev converter.
- Practice times shorter than the exam scale the minimum keystrokes and drop
  the "type the whole passage" condition.

## Windows app

`apps/desktop` puts the typing screen in a Tauri window that works offline. It is
its own Cargo workspace, so engine builds do not need desktop libraries.

On Ubuntu, after `npm install` and `npm run wasm` in `apps/web`:

```bash
sudo apt install nsis mingw-w64 && rustup target add x86_64-pc-windows-gnu
cd apps/desktop && npm install && npm run build:windows
```

The installer lands in `apps/desktop/target/x86_64-pc-windows-gnu/release/bundle/nsis`.
It is not code-signed, so Windows SmartScreen warns about it. The app needs
`WebView2Loader.dll` beside it and Microsoft WebView2, which the installer
downloads if it is missing.
