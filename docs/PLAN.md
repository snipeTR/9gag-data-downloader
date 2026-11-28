# Plan

## 1. Goal

Archive the **pictures and videos** behind your 9GAG data export before posts disappear.

The app:

1. Reads `Your 9GAG data.html` and shows what's inside (account info + per-category counts and date ranges).
2. Offers **Anonymize**: writes a copy of the export with personal info removed.
3. Has a **Download** button that lists the downloadable categories: **Uploads, Saved, Upvotes, Downvotes, Comments** (each can be ticked; Comments is unticked by default).
4. For every ticked category it creates a folder next to the `.exe` (e.g. `saved/`).
5. For every post, one after another, in the background:
   - checks whether the post is still online,
   - if it is, downloads its media (image/video),
   - moves on to the next one.
6. If 9GAG shows a bot check (CAPTCHA), it is shown to the user in the app's **9GAG window**. The user solves it, the download continues by itself.
7. For NSFW posts the user can **log in to 9GAG** in the same window; the session is kept.

## 2. Scope

**In v1**
- Parse every section of the export
- File picker + drag & drop when the HTML is missing
- **Anonymization** — see [ANONYMIZATION.md](ANONYMIZATION.md)
- Info, selection, progress and summary screens
- Post check + media download (Photo, Animated/Video, Article)
- **WebView fetching + showing CAPTCHAs to the user (mandatory)** — see [WEBVIEW_VERIFICATION.md](WEBVIEW_VERIFICATION.md)
- **9GAG login support** for NSFW posts
- Resume (never download the same file twice), `index.csv` per folder
- "Retry errors / login-needed"
- Cancel, speed control (− / +), monitor selection
- **English / Turkish UI** (Turkish when Windows is Turkish, English otherwise)
- First-run intro explaining what the app does

**Low priority (in v1, kept simple)**
- **Comments:** unticked by default. Only the media of commented posts is downloaded; the comment link goes into `index.csv`. No comment text.

**Out of scope**
- Solving CAPTCHAs automatically or bypassing bot protection (solver services, fingerprint spoofing, proxies)
- The app seeing or storing passwords (login only happens on 9GAG's own page)
- Fetching comment **text**

## 3. Technology

The WebView is mandatory, so the app needs WebView2 anyway — a console UI would gain nothing.

| Option | Pros | Cons |
|---|---|---|
| **Tauri 2 + plain HTML/CSS/JS** (chosen) | Real windows and buttons; WebView windows, IPC and permission system (capabilities) out of the box; **no Node/npm** (static files embedded in the exe) | ~6 MB exe; needs the WebView2 runtime (preinstalled on Windows 10/11) |
| Console (ratatui) + separate `wry` window | Minimal UI | Two event loops, hand-written WebView permission/IPC layer |

Core modules (parser, anonymizer, downloader, 9GAG client) are UI-independent Rust and unit-tested.

## 4. Phases

| Phase | Work | Status |
|---|---|---|
| 0 | Plan and docs | ✔ |
| 1 | Tauri skeleton, `parser`, `anonymize`, unit tests | ✔ |
| 2 | File discovery/picking, info screen, Anonymize | ✔ |
| 3 | Selection screen (categories, connection mode, login hint) | ✔ |
| 4 | `HttpFetcher`: post check, response classification, `_config` parsing, media selection | ✔ |
| 5 | Download worker, progress, resume, `index.csv`, content validation (magic bytes) | ✔ |
| 6 | `WebViewFetcher`, 9GAG window, CAPTCHA flow, login/NSFW flow | ✔ |
| 7 | Release exe, icon, error messages, README | ✔ |
| 8 | Speed control, profile reset, anonymize source picker, monitor selection | ✔ |
| 9 | English/Turkish UI, first-run intro, English docs, public repo, CI builds | ✔ |

## 5. Open questions / risks

1. **NSFW + login:** in a sample of a few hundred posts, every NSFW post's media was available without logging in. Login support exists anyway; login detection reads 9GAG's page header and says "unknown" if 9GAG changes its layout.
2. **Article posts:** never seen in samples. Handled by a generic block scan with unit tests, but not verified against a real page.
3. **Rate limits:** unknown. Default pace ~1–1.5 s between posts plus the page and media time (≈ 3 s per post at 1×). Higher speeds raise the chance of HTTP 429 / CAPTCHAs.
4. **9GAG layout changes:** if `window._config` changes, post detection breaks. Both the HTTP and WebView paths share one parser with clear error messages.
5. **Hidden WebView behavior:** Chromium may throttle hidden windows. The 9GAG window is always brought to the front when a CAPTCHA appears; an "off-screen but visible" option exists.
6. **CDN challenge:** never observed. In v1 such a post is marked `error` and can be retried.
7. **Anonymized file is not fully anonymous:** upload/comment links point to public posts (the UI says so).

## 6. Decision log

| Decision |
|---|
| UI: Tauri 2 instead of a console app (WebView is mandatory). |
| Fetch via WebView + show CAPTCHAs to the user is mandatory in v1. CAPTCHAs are never solved automatically. |
| Login flow (NSFW) is part of v1. In Auto mode, an NSFW post without media switches to the WebView. |
| Comments are low priority and unticked by default; no comment text. |
| `_config` is extracted by scanning string boundaries, not by regex. Media is validated by Content-Type **and** magic bytes. |
| TLS: `native-tls` (Windows SChannel) instead of `rustls` (reqwest 0.13's rustls pulls in aws-lc, which may need CMake/NASM). No extra DLLs. |
| An honest User-Agent (`9gag-veri-indirici/<ver> (personal archive tool; Windows)`) is accepted by 9GAG and its CDN. |
| **Incident:** during the first WebView test the hidden 9GAG window autoplayed videos with sound. Fix: WebView2 `--mute-audio --autoplay-policy=user-gesture-required` + muting in the injected script. Verified on the process command line and in the page. |
| Login detection (verified with a real account): when logged in, the header avatar `a.avatar-container[href^="/u/"]` is visible and the "Sign Up/Log In" link (`/signup`) is in the DOM but hidden. Detection checks **visibility**. |
| Logging in triggers a real Cloudflare Turnstile — the user solves it in the 9GAG window. The session survives app restarts. |
| Windows open on a chosen monitor (`settings.json`; default: 2nd monitor if present). |
| Speed control: wait = (1 s + 0–500 ms) × penalty ÷ speed, speed ⅛×…16×, applied live. |
| "Reset browser profile" wipes everything. A 9GAG-cookies-only logout was removed: the 9GAG session survived deleting its cookies. |
| Anonymize lets you pick the source file. |
| UI language follows the Windows UI language (Turkish → Turkish, otherwise English). `index.csv` header/status values follow the language; both languages are read back. Folder/settings names are English (`webview-data`, `settings.json`); the old Turkish names are still picked up if present. |
| `tauri-cli` is not required: release builds use `cargo build --release --features custom-protocol`. CI builds on GitHub Actions (Windows). |
