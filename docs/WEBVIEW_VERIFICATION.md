# WebView fetching and the CAPTCHA flow

## 1. Why

Cloudflare-style bot protection ties a solved check to the **browser engine's cookies and fingerprint**.
Solving a CAPTCHA in Chrome does nothing for the app's own HTTP client (`reqwest`).

So 9GAG pages can also be opened in a **real browser engine inside the app** (WebView2 = Edge/Chromium).
If a check appears, the user solves it **in that window**; the cookie stays in the same engine and the next posts go through.

## 2. Principles

- The **user** always solves CAPTCHAs. The app never clicks anything and never uses solver services.
- No fingerprint spoofing, no proxies, no automation hiding. WebView2 is used as the plain Edge engine it is.
- Data coming from the 9GAG window is **untrusted** and validated in Rust (§6).

## 3. Connection modes

| Mode | Behavior | Speed |
|---|---|---|
| **Auto** (default) | Starts with HTTP (`reqwest`). On the first challenge **or the first NSFW post without media** it switches to the WebView for the rest of the session. | fast, slows down if needed |
| **Always use the 9GAG window** (recommended when logged in) | Every post page opens in the WebView, i.e. with the logged-in session | slower |

Media files are downloaded with `reqwest` from the CDN (`*.9cache.com`) in both modes.

## 4. The 9GAG window

- A second Tauri window, label `ninegag`.
- **Hidden** by default. Options: "Always show the 9GAG window", "Keep it visible but off-screen" (against Chromium throttling hidden pages).
- When a check appears or login is requested it is **always** centered on the chosen monitor, brought to the front and focused.
- Same WebView2 data folder as the main window: `<exe folder>\webview-data\` (an old `webview-veri\` is reused if present). Cookies survive restarts.
- Both windows use the same browser arguments (`window::BROWSER_ARGS`), including `--mute-audio` (§10).
- Closing it with × only hides it.

## 5. Reading the page

An **initialization script** (`app/inject.js`) runs on every page load in that window:

```text
on DOMContentLoaded:
  1. window._config?.data?.post exists → report {kind: "post", expectedId, loggedIn, post: {…}}
  2. else 404 (navigation responseStatus or title) → report {kind: "not_found"}
  3. else challenge markers (title "Just a moment", Cloudflare iframe, .cf-turnstile, g-recaptcha, h-captcha, #challenge-form)
                                                   → report {kind: "challenge"}
  4. else watch the DOM for 20 s → report {kind: "unknown"}
  + 3 s later: report {kind: "status", loggedIn}
```

`report` = one Tauri IPC call: `ninegag_report`.
The challenge page also lives on 9gag.com, so the script runs there too. After the user solves it Cloudflare loads the real page, the script reports `post` and **the download continues without any extra click**.

## 6. Security

| Rule | How |
|---|---|
| Least privilege | `capabilities/ninegag.json`: only the `ninegag` window, only `remote.urls = ["https://9gag.com/*"]`, only `ninegag_report`. No file system, shell or dialogs. |
| Main window separate | `capabilities/main.json`: only `main`, local UI, app commands + dialog. |
| Validate everything | `expectedId` must match the post being fetched, `post.id == expectedId`, media URLs must be `https://*.9cache.com`, payload < 1 MB. Anything else is dropped. |
| Origin check | `ninegag_report` is rejected unless it comes from the `ninegag` window **and** a 9gag.com URL. Main-window commands reject every other window. |
| New windows | Blocked, except login providers (`9gag.com`, `facebook.com`, `accounts.google.com`, `appleid.apple.com`) which open as plain popups **without** IPC. |

## 7. Challenge flow

```
fetch_post(id)
  ├─ HTTP mode: challenge? ── yes ─► switch to WebView, fetch the same post there
  └─ WebView mode: navigate to /gag/<id>, wait for a report (45 s timeout)
        ├─ post       → download media, continue
        ├─ not_found  → deleted, continue
        ├─ unknown    → error, continue
        └─ challenge  → PAUSE
                         • the 9GAG window comes to the front
                         • yellow banner in the main window
                         • the user solves the check
                         • script reports "post" → window hides again → continue automatically
                         • no timeout: waits until solved, "Wait 10 min" or "Stop"
```

Banner buttons: **Bring 9GAG window to front**, **Wait 10 min** (hide window, count down, retry; doubles the penalty), **Try again now**, plus the global **Stop**.

### CDN challenge
Not observed so far. If the CDN answers with HTML/a challenge, the file is **not** saved and the post is marked `error` (note `cdn_challenge`); "Retry errors" tries again later.

## 8. Login and NSFW

- **"Log in to 9GAG"** is on the selection and progress screens. It shows the 9GAG window on `https://9gag.com/login`.
- The user logs in on 9GAG's own page (email/password or Facebook/Google/Apple popups). The app never sees or stores the password.
- Logging in triggered a real **Cloudflare Turnstile** in testing; the user solved it in the window.
- The session is stored in `webview-data\` and survives restarts. **"Reset browser profile"** wipes everything (cookies, cache, all logins).
- Login state ("logged in / not logged in / unknown") comes from `inject.js`: a visible header avatar linking to `/u/<user>` → logged in; a visible `/signup` "Sign Up/Log In" link → not logged in; on the login/signup page → unknown. (The `/signup` link stays in the DOM when logged in but is hidden, so visibility matters.)
- If login is requested during a download, the worker pauses after the current post and waits for **Continue**.

NSFW handling:

```
HTTP: NSFW without media   → (Auto) switch to the WebView, fetch the same post there
WebView: NSFW with media   → download
WebView: NSFW without media
   ├─ not logged in → nsfw_login_required (first time: info banner "log in, then retry")
   └─ logged in     → no_media
```

## 9. Testing

A real CAPTCHA can't be triggered on demand, so the flow was tested with a page that pretends to be a challenge (post data hidden, `#challenge-form` added) via the WebView2 DevTools protocol in debug builds. See [TESTING.md](TESTING.md).

## 10. Sound and autoplay

9GAG autoplays videos and ads with sound — very noticeable from a hidden window.
- WebView2 flags: `--mute-audio` (everything, including ad iframes) and `--autoplay-policy=user-gesture-required`. Both windows must use the **same** flags because they share a profile.
- Fallback in `inject.js`: every `<video>`/`<audio>` is muted and paused; `play()` is neutralized.
- Media is downloaded from the CDN separately, the page player never needs to run.
