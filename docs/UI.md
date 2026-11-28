# UI

One Tauri window (`main`), one HTML page; screens swap inside it.
Flow: **Info → Select → Progress → Summary**, plus **File not found**, the **CAPTCHA banner**, the **Anonymize** dialog and the **first-run intro**.
A hidden second window is the **9GAG window** ([WEBVIEW_VERIFICATION.md](WEBVIEW_VERIFICATION.md)).

Text follows the Windows UI language (Turkish / English). Mockups below use example values, not real data. Light/dark theme follows the system.

## First-run intro

Shown once on first start (remembered in `settings.json`), reopened any time with the **?** button.

```
┌ Hey 9gagger 👋 ───────────────────────────────────────────────────┐
│ Your 9GAG data export is basically a giant list of links — not a  │
│ single meme inside. This app goes through every post you uploaded, │
│ saved, upvoted, downvoted or commented on, and if it's still       │
│ alive, saves the picture/video to your PC. …                       │
│ How to use it                                                     │
│  1. Ask 9GAG for a copy of your personal data …                    │
│  2. Put it next to this .exe …                                     │
│  3. Hit Download, tick what you want, press Start …                │
│  4. If a captcha pops up, that's your cue …                        │
│ Good to know                                                       │
│  • Stopped halfway? Just start again …                             │
│  • Use − / + to change the speed …                                 │
│  • Sharing your export? Hit Anonymize first …                      │
│  • Everything stays on your PC …                                   │
│                                          [ Got it, let's go ]      │
└───────────────────────────────────────────────────────────────────┘
```

## 0. File not found

```
┌ 9GAG Data Downloader ─────────────────────────────────────── ? ┐
│  Couldn't find "Your 9GAG data.html"                             │
│  Looked in: C:\…\9gag-downloader\                                │
│  You get this file by requesting your personal data from 9GAG …  │
│  ┌ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┐                │
│  │        Drop your HTML file here            │                  │
│  └ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ┘                │
│                         [ Choose file… ]   [ Quit ]              │
│  ✖ This is not a 9GAG data export …    ← on a wrong file         │
└──────────────────────────────────────────────────────────────────┘
```

Several exports next to the exe → a short list to pick from.

## 1. Info

```
┌ 9GAG Data Downloader ──────── [Other file…] [Reset browser profile] [?] ┐
│ File: Your 9GAG data.html                                                │
│ Account                                                                  │
│  Username      example_user           Email   e***@example.com  show     │
│  Creation      2015-01-02 …           …                                  │
│ Content                                                                  │
│  Category    Count   First        Last         Downloaded                │
│  Uploads        12   2018-01-01   2024-01-01   0                         │
│  Saved           5   …                                                   │
│  Upvotes      3000   …                                                   │
│  Downvotes       8   …                                                   │
│  Comments     1500 (1400 posts)                                          │
│ IP addresses: 12 (5 distinct)  show                                      │
│                     [ Anonymize ]   [ Download ]                         │
└──────────────────────────────────────────────────────────────────────────┘
```

- Email masked by default ("show"/"hide").
- "Downloaded" counts `downloaded` rows in each folder's `index.csv`.

## 2. Select

```
┌ What should we save? ─────────────────────────────────────── ? ┐
│ ☑ Uploads    12 posts · ~36s (~1 min in the 9GAG window)        │
│ ☑ Saved       5 posts · …                                       │
│ ☐ Upvotes  3000 posts · ~2.5 h (…)                              │
│ ☑ Downvotes   8 posts · …                                       │
│ ☐ Comments 1400 posts · low priority: media only, no text       │
│                                              [ Select all ]     │
│ ⚠ Some NSFW posts may only show their media when logged in.     │
│   Login: not logged in   [ Log in to 9GAG ] [ Reset browser profile ] │
│ Connection mode                                                 │
│  ◉ Auto: start fast; switch to the 9GAG window if needed        │
│  ○ Always use the 9GAG window: logged-in session, slower        │
│ ☐ Always show the 9GAG window                                   │
│ ☐ Keep the 9GAG window visible but off-screen                   │
│ Open windows on this display: [ Display 2 (1920×1080) ▾ ]       │
│ Saving to: C:\…\                                                │
│                               [ Back ]   [ Start ]              │
└─────────────────────────────────────────────────────────────────┘
```

- Comments is unticked by default and "Select all" leaves it alone.
- Categories with 0 posts are disabled.
- Logged in → the "Always use the 9GAG window" mode is marked as recommended (not forced).
- Time estimates use the measured ~3 s/post (HTTP) and ~5 s/post (9GAG window) at 1×.

## 3. Progress

```
┌ Downloading ─────────────────────────────────────────────────────┐
│ Mode: Auto (currently HTTP) · Login: not logged in               │
│ Saved       ███████████████████  5/5  ✔                          │
│ Downvotes   ████████░░░░░░░░░░░  3/8                             │
│ Now: aXXXXXX "Some title" (4/8)   ██████░░░░ 1.8 MB / 3.2 MB      │
│ Downloaded 8 · Deleted 1 · Login needed 0 · No media 0 · Error 0 · Skipped 0 │
│ Speed: [−] 1× [+]   wait between posts ~1.3s · last 1 min: 20 posts │
│ Recent events                                                    │
│  ✔ 2020-05-05_aXXXXXX.mp4                                        │
│  ✖ deleted (404) aYYYYYY                                         │
│ [ Stop ]  [ Log in to 9GAG ]  [ Show 9GAG window ]               │
└──────────────────────────────────────────────────────────────────┘
```

- **Log in to 9GAG** pauses after the current post and opens the login page; then **Continue**.
- The first `nsfw_login_required` shows a blue hint; the download keeps going.
- Speed ≥ 4× shows a rate-limit/CAPTCHA warning.

### CAPTCHA banner

```
┌──────────────────────────────────────────────────────────────────┐
│ ⚠ 9GAG wants to check you're human. Download paused.             │
│   Solve it in the "9GAG" window that just popped up — the        │
│   download continues by itself.            Check #1 this session  │
│ [ Bring 9GAG window to front ] [ Wait 10 min ] [ Try again now ] │
└──────────────────────────────────────────────────────────────────┘
```

Solved → banner disappears, the 9GAG window hides (unless "always show"), download continues.
"Wait 10 min" → countdown banner. Closing the 9GAG window with × only hides it.

## 4. Summary

```
┌ Done ────────────────────────────────────────────────────────────┐
│ Category   Downloaded Deleted Login needed No media Error Skipped │
│ Saved               4       1            0        0     0      0 [Open folder] │
│ Downvotes           6       0            2        0     0      0 [Open folder] │
│ [ Retry errors / login-needed (2) ]   [ Back to start ]          │
└──────────────────────────────────────────────────────────────────┘
```

## Dialogs

- **Anonymize:** source path + "Choose another file…", what gets removed, the "not fully anonymous" note; then result + "Load the new file".
- **Reset browser profile:** confirmation; wipes cookies, cache and all logins. Disabled during a download.

## Shortcuts

| Key | Where | Action |
|---|---|---|
| Enter | Info | Download |
| Esc | Select | Back |
| Ctrl+O | File not found | Choose file |
