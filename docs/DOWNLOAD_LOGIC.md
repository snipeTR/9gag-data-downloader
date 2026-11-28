# Download logic

## 1. Is the post still online?

`GET https://9gag.com/gag/<postId>`

| Result | Meaning |
|---|---|
| `200` + `window._config = JSON.parse("…")` with `data.post` | Online → media info comes from the JSON |
| `404` (title `9GAG - 404 Nothing here`) | Deleted → recorded as deleted, next post |
| `429` / `5xx` / timeout | Temporary → retried with growing back-off (§5) |
| `403`/`503` or challenge markers | **Bot check (CAPTCHA)** → switch to the WebView, show it to the user if needed (§8) |
| `200` but no/broken JSON and no challenge marker | Parse error → recorded as error, next post |

The CDN alone is not reliable (`img-9gag-fun.9cache.com/photo/<id>_700b.jpg` also returns 200 for animated posts), so **the page JSON is always the source of truth**. CDN URLs are never guessed.

Normal 9GAG pages also contain words like `turnstile` and `challenge-platform` (config and Cloudflare scripts), so post data is looked for first and challenge markers only if there is none.

## 2. Page JSON

```text
window._config = JSON.parse("<escaped JSON text>");
```

Parsing (`ninegag/page_json.rs`) — **no regex**, string boundaries are scanned by hand:
1. Find `window._config = JSON.parse("` (whitespace tolerant).
2. Walk the characters after the opening quote: `\` skips the next char; the first **unescaped** `"` ends the string.
3. Decode the raw text as a JSON string literal with `serde_json` (`\"`, `\\`, `\uXXXX`, `\/`). JS-only escapes (`\'`, `\xHH`) are handled as a fallback.
4. Parse the result again with `serde_json` → the `_config` object.
5. Errors are reported per step: marker missing / string not terminated / bad escape / bad JSON.

```text
_config.data.post
 ├─ id, title, type, nsfw, creationTs, commentsCount, url
 └─ images
     ├─ image700   { url, width, height }                          ← image
     ├─ image460   { url, width, height }
     └─ image460sv { url, hasAudio, h265Url?, av1Url?, … }         ← video
```

## 3. What gets downloaded

| `post.type` | File | Extension |
|---|---|---|
| `Photo` | `images.image700.url` (else `image460`) | from the content |
| `Animated` / `Video` (`image460sv` present) | `image460sv.url`: H.264 MP4, plays everywhere | `.mp4` |
| `Article` | every image/video in the article blocks, `_1`, `_2`… | from the content |
| Unknown type | `image700` if present | from the content |
| NSFW without media | nothing; in Auto mode switch to the WebView; `nsfw_login_required` if not logged in | – |

Only `https://*.9cache.com/...` URLs are accepted.

### Content validation (every download)
1. **Content-Type** must be `image/*` or `video/*`; `text/html` means challenge page (§8).
2. **Magic bytes** (first 16 bytes) decide the extension:

| Format | First bytes |
|---|---|
| JPEG | `FF D8 FF` |
| PNG | `89 50 4E 47 0D 0A 1A 0A` |
| GIF | `GIF8` |
| WebP | `RIFF....WEBP` |
| MP4 | `ftyp` at offset 4 |
| WebM | `1A 45 DF A3` |

If the content starts with `<` (HTML) it is always rejected — a challenge page is never saved as `.jpg`/`.mp4`.
If `Content-Length` is known, the byte count must match.

## 4. Folders and file names

```
<exe folder>\
  9gag-indirici.exe
  Your 9GAG data.html
  uploads\  saved\  upvotes\  downvotes\  comments\     ← media + index.csv
  webview-data\                                          ← 9GAG window browser profile
  settings.json                                          ← monitor, speed, intro flag
```

File name: **`<YYYY-MM-DD>_<postId>[_<n>].<ext>`**, e.g. `2020-05-05_aXXXXXX.mp4`.
- The date comes from the export's "Creation Time" (when you voted/saved/commented), so Explorer sorts chronologically.
- Titles are **not** used in file names (forbidden characters, length limits, emoji). Titles live in `index.csv`.
- Comments: if you commented on a post several times, its media is downloaded once; each comment gets its own `index.csv` row.
- Downloads go to `<name>.part` first and are renamed only after validation.

## 5. Being polite

- **One post at a time**, one connection.
- Wait between posts: `(1000 ms + 0–500 ms random) × penalty ÷ speed` (§9).
- `429` / `5xx` / network error: 3 retries, 2 → 4 → 8 s; `Retry-After` is honored.
- 10 errors in a row: the worker pauses and asks the user to continue.
- Every 500 posts: a 60 s break.
- Timeouts: connect 15 s, total 120 s (large videos).
- HTTP cookies live for the session; the WebView keeps its cookies in `webview-data\`.

## 6. Resume: `index.csv`

Every category folder has an `index.csv` (UTF-8 with BOM so Excel opens it correctly):

```csv
date,post_id,comment_id,title,link,status,files,post_date,note
2020-05-05 12:00:03,aXXXXXX,,Some title,https://9gag.com/gag/aXXXXXX,downloaded,2020-05-05_aXXXXXX.mp4,2020-05-04 08:13:12,
2020-04-01 08:00:05,aYYYYYY,,Other title,https://9gag.com/gag/aYYYYYY,deleted,,,404
```

- Header and status values follow the UI language (Turkish: `tarih,…`, `indirildi`, `silinmis`, …). **Both languages are read back**, so switching languages never breaks resume.
- `date`: export timestamp (used in the file name). `post_date`: the post's real creation time from the page (`creationTs`, UTC).
- Status values: `downloaded`, `deleted`, `error`, `nsfw_login_required`, `no_media`.
- The same post may have several rows (e.g. `error`, later `downloaded`): **the last row wins**.

On start:
- `downloaded` and the files exist → **skip**
- `deleted`, `no_media` → **skip**
- `error`, `nsfw_login_required` or no row → **process**

**"Retry errors / login-needed"** (summary screen) only queues posts whose last status is `error` or `nsfw_login_required`.
Each row is appended and flushed right after the post — closing the app loses at most one post.

## 7. Order

Categories: Uploads → Saved → Downvotes → Comments → Upvotes (small ones first). Within a category: export order (newest first).

## 8. Bot protection / CAPTCHA

- CAPTCHAs are **never solved automatically**: no solver services, no fingerprint spoofing, no proxies/IP rotation.
- If needed, **the user solves it** in the app's 9GAG window (WebView2); the app detects, pauses, shows the window and continues afterwards.
- First line of defense is not triggering it: slow, one connection, honest User-Agent, back-off.

Challenge detection on the HTTP path (`ninegag/classify.rs`), any of:
- header `cf-mitigated: challenge`
- status `403`/`503` with `server: cloudflare`
- body markers: `<title>Just a moment`, `cf-chl-`, `cf_chl_opt`, `/cdn-cgi/challenge-platform/h/`, `Attention Required! | Cloudflare`, `g-recaptcha`, `h-captcha`, `cf-turnstile`, `challenge-form` (only when the page has no post data)

Why a WebView: Cloudflare-style protections bind a solved check to the browser engine's cookies and fingerprint. Solving it in Chrome doesn't help the app's own HTTP client; solving it in the same engine (WebView2) does. Details: [WEBVIEW_VERIFICATION.md](WEBVIEW_VERIFICATION.md).

## 9. Speed control

The **−  1×  +** buttons on the progress screen change the wait between posts:

```
wait    = (1000 ms + 0–500 ms random) × penalty ÷ speed
speed   ∈ {⅛, ¼, ½, 1, 2, 4, 8, 16}    + → ×2, − → ÷2   (settings.json: "speed")
penalty ∈ 1…10                         doubled when "Wait 10 min" is chosen on a CAPTCHA
```

- The wait is recomputed every 200 ms, so the buttons take effect immediately.
- Page and media download time doesn't change. Measured at 1×: ~20 posts/min (~3 s per post, ~1.25 s of it waiting), so gains flatten out above ~4×.
- At 4× and above the UI warns that 429s and CAPTCHAs become more likely.
- The UI shows how many posts were processed in the last minute.
