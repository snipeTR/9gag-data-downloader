# Architecture

Tauri 2 app. UI in plain HTML/CSS/JS, logic in Rust.

## 1. Layout

```
9gag_data_downloader/
├─ README.md
├─ docs/
├─ .github/workflows/build.yml     Windows CI: test + release build, Release on v* tags
├─ ui/                             static UI, no Node/npm, embedded in the exe
│  ├─ index.html                   one page; screens are <section>s
│  ├─ i18n.js                      EN/TR dictionary, t(), applyI18n()
│  ├─ app.js                       screens, events, commands (window.__TAURI__)
│  └─ style.css                    light/dark theme
└─ src-tauri/
   ├─ Cargo.toml / build.rs        build.rs declares app commands → permissions
   ├─ tauri.conf.json              frontendDist = ../ui, withGlobalTauri, no static windows
   ├─ capabilities/
   │  ├─ main.json                 main window: app commands + dialog
   │  └─ ninegag.json              9GAG window: ONLY ninegag_report, ONLY https://9gag.com
   ├─ src/
   │  ├─ main.rs                   → app::run()
   │  ├─ lib.rs
   │  ├─ i18n.rs                   language detection (Windows UI language), tr!() macro
   │  ├─ model.rs                  ExportData, PostEntry, CommentEntry, Category, Timestamp
   │  ├─ parser.rs                 HTML → ExportData
   │  ├─ anonymize.rs              HTML → anonymized HTML + verification
   │  ├─ index_csv.rs              index.csv read/append, bilingual status values
   │  ├─ media_check.rs            Content-Type + magic bytes
   │  ├─ locate.rs                 finding the export next to the exe
   │  ├─ ninegag/
   │  │  ├─ mod.rs                 PostInfo, MediaRef, PostResult
   │  │  ├─ page_json.rs           window._config extraction, media selection
   │  │  ├─ classify.rs            HTTP response → post / 404 / challenge / error
   │  │  └─ http.rs                HttpFetcher, download_media (.part → validate → rename)
   │  └─ app/
   │     ├─ mod.rs                 Tauri builder, main window, command registration
   │     ├─ commands.rs            #[tauri::command]s
   │     ├─ downloader.rs          the worker: queue, mode switch, CAPTCHA wait, pacing, index.csv
   │     ├─ window.rs              9GAG window, browser args (mute), inject.js
   │     ├─ display.rs             monitors, settings.json (monitor, speed, intro flag)
   │     ├─ state.rs               AppState, Control, Report
   │     ├─ events.rs              events to the UI
   │     └─ inject.js              script injected into 9GAG pages
   └─ tests/                       parser, anonymize, i18n, real-pages (opt-in)
      └─ fixtures/ornek.html       FAKE export (no real data)
```

## 2. Crates

| Crate | Used for |
|---|---|
| `tauri` 2, `tauri-plugin-dialog` | windows, IPC, events, capabilities, file dialog |
| `scraper` | parsing the export |
| `regex` | IDs from links, anonymizer section split |
| `reqwest` 0.13 (`native-tls`, `cookies`, `stream`, `gzip`) | page + media downloads; Windows SChannel TLS, no extra DLLs |
| `tokio` | timers, channels, files (on Tauri's runtime) |
| `serde`, `serde_json` | 9GAG JSON, IPC payloads |
| `chrono`, `csv`, `url`, `futures-util` | dates, index.csv, URL checks, streaming |
| `sys-locale` | Windows UI language |

## 3. Windows and flow

```
┌──────── main window (ui/) ───────────┐        ┌──── ninegag window ─────────┐
│ Info → Select → Progress → Summary   │        │ https://9gag.com/gag/<id>   │
│ invoke(): load_export, start_download│        │ hidden by default           │
│ listen(): "indirme", "giris"         │        │ inject.js on every load     │
└───────▲──────────────────┬───────────┘        └──────┬──────────▲───────────┘
        │ emit("indirme")  │ invoke(control)           │ invoke(   │ navigate(url)
        │                  ▼                           │ ninegag_  │ show()/hide()
┌───────┴──────────── Rust: downloader task ───────────▼ report) ──┴───────────┐
│ for category: create folder, read index.csv                                   │
│   for post: skip? → fetch (HTTP, or WebView after a challenge/NSFW switch)    │
│     challenge → show window, emit, wait (no timeout) for post / wait / stop   │
│     download media (.part → validate → rename), append index.csv, emit        │
│     pace: (1 s + jitter) × penalty ÷ speed, checking cancel/pause             │
└──────────────────────────────────────────────────────────────────────────────┘
```

Events (`emit("indirme", …)`, tagged by `tur`): `basladi`, `kategori_basladi`, `post_basladi`, `bayt`, `post_bitti`, `kategori_bitti`, `mod_degisti`, `dogrulama_gerekli`, `dogrulama_cozuldu`, `giris_gerekli_ilk`, `duraklatildi`, `devam_ediyor`, `bekliyor`, `bitti`, `hata`.
(Event names and status keys are stable internal identifiers; user-facing text comes from the UI dictionary or the backend's `tr!()`.)

Commands:
- Files: `initial_state`, `load_export`, `summary`, `anonymize_export(overwrite, path?)`
- Download: `start_download(categories, mode, retryOnly, opts)`, `control(cancel|resume|retry_later)`
- 9GAG window: `open_login`, `show_ninegag_window`, `reset_browser_profile`
- Settings: `monitors`, `set_monitor`, `speed`, `set_speed`, `app_info`, `set_intro_seen`
- Misc: `open_folder`, `quit`
- 9GAG window only: `ninegag_report`

## 4. Finding the export

1. Command-line argument (dragging the HTML onto the exe works too)
2. `Your 9GAG data.html` next to the exe
3. Files matching `*9GAG*data*.html` next to the exe; several → the user picks
4. Nothing → "couldn't find" screen with a file dialog and drag & drop; the app stays open
5. Not an export → clear error, back to that screen

Output always goes next to the **exe** (`current_exe()`), not the working directory.

## 5. Language

`i18n::detect()` reads the Windows UI language (`sys-locale`): `tr*` → Turkish, anything else → English (`NINEGAG_LANG=tr|en` overrides it for testing).
The UI gets it via `app_info` and fills `[data-i18n]` elements from `ui/i18n.js`. Backend messages use `tr!("…", "…")`.

## 6. Building

```powershell
cd src-tauri
cargo test                                            # unit + integration tests
cargo build                                           # debug (with console)
cargo build --release --features custom-protocol      # release, UI embedded
```

Without `custom-protocol` a release exe can't find its UI. The binary is called `ninegag-indirici.exe` (Cargo targets can't start with a digit); CI and releases ship it as `9gag-indirici.exe`.

Environment variables: `NINEGAG_LANG` (`tr`/`en`) and `NINEGAG_BASE_DIR` (use another folder than the exe's) work in every build; `NINEGAG_DEBUG_PORT` (WebView2 remote debugging port) only in debug builds. User-facing list: README → "Options & settings".
