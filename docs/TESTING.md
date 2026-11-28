# Testing

## Automated: `cd src-tauri && cargo test`

> Close the app first — Windows locks a running debug exe and the build fails.

| File | Covers |
|---|---|
| `tests/parser_test.rs` | Fake fixture: counts, entities, empty title, broken date, BOM, not-an-export, unknown section. With a local real export (never committed): general invariants (no warnings, 7-char IDs, parsed dates, comment IDs). |
| `tests/anonymize_test.rs` | Redacted/kept keys, IP removal, content unchanged, no leaks, username-in-title is a warning, file write + no-overwrite. Same checks on a local real export if present. |
| `tests/i18n_test.rs` | Messages in both languages; `index.csv` written in one language and read back in the other. |
| `tests/real_pages_test.rs` | Opt-in: `NINEGAG_SAMPLE_DIR` with saved 9GAG pages (`<Type>_<nsfw>_<id>.html`, `404.html`). |
| `src/media_check.rs` | JPEG/PNG/GIF/WebP/MP4/WebM sniffing, HTML rejection, Content-Type |
| `src/index_csv.rs` | write/read, last row wins, BOM, single header |
| `src/locate.rs` | name pattern, lookup order |
| `src/ninegag/page_json.rs` | `_config` extraction (escapes, emoji, `\'`, whitespace variants, errors), video/image/Article selection, foreign host rejection |
| `src/ninegag/classify.rs` | live post despite Cloudflare scripts, 404, challenge variants, 429/5xx |
| `src/app/display.rs` | speed normalization |

CI (`.github/workflows/build.yml`) runs the same tests on `windows-latest`; tests that need a real export skip themselves.

## End-to-end (real app, real 9GAG)

Debug builds open a WebView2 remote-debugging port when `NINEGAG_DEBUG_PORT` is set; a small DevTools-protocol script clicked buttons and read the screens. Tests used a copy of a real export in a separate folder.

| Scenario | Result |
|---|---|
| Info screen | categories, counts and date ranges correct; email masked |
| Auto mode, two small categories | all downloaded, no `.part` left, every extension matches its content (a `.jpg` URL that served PNG was saved as `.png`), `index.csv` with BOM and `post_date` |
| Resume | same selection again → everything skipped in < 1 s |
| Always-9GAG-window mode | all downloaded (inject.js → IPC → Rust works) |
| Sound | WebView2 runs with `--mute-audio` and the autoplay flag; on a 9GAG page: 2 videos, 0 playing, 0 unmuted |
| CAPTCHA flow (simulated challenge page) | detected → banner + window in front → waits on the same post → "Wait 10 min" hides the window and counts down → "Try now" → challenge again, window in front again → solved → banner gone, window hidden (checked via Win32), "done" logged, nothing lost |
| Real login | form submitted → **real Cloudflare Turnstile** → solved by a human in the 9GAG window → logged in; detection fixed to use visibility; session survived a restart |
| Logged-in download | all uploads of the test account downloaded, no CAPTCHA |
| Guest NSFW scan (HTTP, a few hundred random upvotes) | every NSFW post still had media without login; no Article posts seen |
| Monitor | main and 9GAG windows centered on display 2 (checked via Win32) |
| Speed | 2→2, 3→4, 100→16, 0.01→⅛; saved to settings; 1× ≈ 20 posts/min in a real run |
| Anonymize | from the UI with source picker: account fields redacted, IP rows removed, counts unchanged; bad path → clear error |
| 9GAG-cookies-only logout | **failed** (session survived) → removed |
| Reset browser profile | 9GAG opens as guest afterwards |
| File not found / wrong file / several exports | correct screens and messages |
| Languages | `NINEGAG_LANG=en` / `tr`: window title, screens and intro in the right language |
| Release exe (empty folder, no env vars) | UI embedded, no console, `webview-data\` next to the exe, sound flags on, no debug port |
| GitHub release asset | downloaded, SHA-256 matches, starts correctly |

## Not tested / known limits

- A real CAPTCHA **during a download** (only seen on the login form).
- Facebook/Google/Apple login popups (allowed by code, not exercised).
- Article posts (never encountered).
- CDN challenge (never encountered; marked `error`, retryable).
- A full multi-hour run of a large Upvotes list.
- Drag & drop with a real mouse (the Tauri `tauri://drag-drop` event is wired).
