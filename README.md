# 9GAG Data Downloader 🏛️

**Your 9GAG data export is just a giant list of links. This turns it into an actual meme archive — before the posts vanish.**

[🇹🇷 Türkçe açıklama aşağıda](#-türkçe)

> Unofficial fan-made tool. Not affiliated with, endorsed by or connected to 9GAG.

When you ask 9GAG for your personal data you get `Your 9GAG data.html`: thousands of links to stuff you uploaded, saved, upvoted, downvoted and commented on — but not a single picture or video. This little Windows app goes through that list, checks which posts are still alive and saves their media to your PC.

## What it does

- 📋 Reads your export and shows what's in it (account info, counts, date ranges)
- ⬇️ Downloads images & videos for **Uploads, Saved, Upvotes, Downvotes** and (optionally) the posts you **commented** on
- 🔁 **Resumes** where it stopped — already downloaded posts are skipped
- 🧑‍⚖️ If 9GAG shows a **captcha**, you solve it in the app's 9GAG window and the download keeps going (it never tries to cheat bot protection)
- 🔒 Optional **9GAG login** for NSFW posts that need it (you log in on 9GAG's own page; the app never sees your password)
- 🕶️ **Anonymize** your export before sharing it (email, IPs, username… wiped)
- 🐢🐇 **Speed control** (− / +), sound muted, windows on the monitor you choose
- 🇬🇧🇹🇷 English or Turkish UI, following your Windows language

## Download

Grab `9gag-indirici.exe` from **[Releases](../../releases/latest)** — a single portable exe, no installer.

Needs Windows 10/11 with the WebView2 runtime (already there on almost every PC).

> **"Windows protected your PC"?** The exe isn't code-signed (that costs money 😅), so SmartScreen may complain.
> Click **More info → Run anyway**. Every release ships with a `.sha256` file if you want to verify it, and the source is right here.

## How to use

1. **Get your data:** request a copy of your personal data from 9GAG. You'll receive `Your 9GAG data.html`.
2. **Put the exe next to it** (or drag the HTML onto the window / use "Choose file…").
3. **Download → tick categories → Start.** Grab a coffee: at default speed it's ~20 posts per minute, so a few thousand upvotes take a few hours.
4. **Captcha popped up?** That's your cue — solve it in the 9GAG window, the rest is automatic.
5. Files land next to the exe:

```
uploads\  saved\  upvotes\  downvotes\  comments\
   2020-05-05_aXXXXXX.mp4
   2020-05-04_aYYYYYY.jpg
   index.csv        ← what was downloaded, deleted, failed (opens in Excel)
```

File names start with the date you saved/voted/commented, so they sort nicely.

## FAQ

**Will this get me banned?** It goes one post at a time with a pause in between and uses an honest User-Agent. Cranking the speed up to 8–16× makes rate limits and captchas more likely — you've been warned. 🐌

**Why does it need a browser window?** Cloudflare ties a solved captcha to the browser that solved it. So the app has its own (muted, usually hidden) browser window where *you* can solve it.

**Deleted posts?** They're marked as deleted in `index.csv`. Nothing to download there, sadly. 🪦

**Comment texts?** Not in the export and not downloaded — only the media of posts you commented on.

**Where's my data?** Only on your PC: next to the exe. Nothing is uploaded anywhere. "Reset browser profile" wipes the app's cookies and logins.

## Options & settings

Most things are buttons in the app. The few that aren't are listed here.

### Language

The UI follows your **Windows display language**: Turkish Windows gets Turkish, everything else gets English. To force a language, set the `NINEGAG_LANG` environment variable to `en` or `tr` before starting the exe.

```powershell
# PowerShell, this window only
$env:NINEGAG_LANG = "en"; .\9gag-indirici.exe
```

```bat
:: start-english.bat, put it next to the exe and double-click it
@echo off
set "NINEGAG_LANG=en"
start "" "%~dp09gag-indirici.exe"
```

```bat
:: Permanent for your user account (takes effect for newly started programs)
setx NINEGAG_LANG en
:: undo
reg delete HKCU\Environment /v NINEGAG_LANG /f
```

Any value starting with `tr` means Turkish; anything else means English.

### Command line

| Usage | What it does |
|---|---|
| `9gag-indirici.exe` | Looks for `Your 9GAG data.html` (or any `*9GAG*data*.html`) next to the exe |
| `9gag-indirici.exe "D:\backup\Your 9GAG data.html"` | Opens that file instead. The first argument ending in `.html`/`.htm` is used |
| Drag the HTML onto the exe | Same as above |

### Environment variables

| Variable | Values | What it does |
|---|---|---|
| `NINEGAG_LANG` | `en`, `tr` | Forces the UI language (see above) |
| `NINEGAG_BASE_DIR` | a folder path | Puts downloads, `settings.json` and the browser profile in that folder instead of next to the exe |
| `NINEGAG_DEBUG_PORT` | a port number, e.g. `9222` | **Developer builds only** (ignored by release exes): opens the WebView2 remote-debugging port |

### `settings.json`

Created next to the exe the first time you change something. The app writes it for you, but you can edit it while the app is closed.

```json
{ "monitor": 2, "speed": 1.0, "intro_seen": true }
```

| Key | Values | Same as |
|---|---|---|
| `monitor` | `1` = primary display, `2`, `3`… = the others, left to right | "Open windows on this display" on the Download screen. If not set: display 2 when you have two or more, otherwise display 1 |
| `speed` | `0.125` … `16`, rounded to the nearest power of two (`1` = default, ~20 posts/min) | the **−** / **+** buttons |
| `intro_seen` | `true` / `false` | `false` shows the welcome screen again on the next start (or just click **?**) |

### Keyboard shortcuts

| Key | Where | Action |
|---|---|---|
| `Enter` | Info screen | Download |
| `Esc` | Category selection | Back |
| `Ctrl+O` | "Couldn't find the file" screen | Choose file |

### Files next to the exe

| Path | What it is |
|---|---|
| `uploads\`, `saved\`, `upvotes\`, `downvotes\`, `comments\` | Downloaded media plus `index.csv` per category. Delete a row (or the file) and it gets downloaded again on the next run |
| `webview-data\` | The 9GAG window's browser profile (cookies, login). Delete it, or use **Reset browser profile**, to log out |
| `settings.json` | Settings (see above) |
| `Your 9GAG data_anon.html` | Created by **Anonymize**. Your original file is never changed |

## Build from source

```powershell
cd src-tauri
cargo test
cargo build --release --features custom-protocol
# → target\release\ninegag-indirici.exe
```

Rust + [Tauri 2](https://tauri.app), plain HTML/JS UI (no Node needed). GitHub Actions builds the Windows exe on every push and attaches it to a release for `v*` tags.

## Docs

| | |
|---|---|
| [PLAN](docs/PLAN.md) | goals, scope, decisions |
| [DATA_FORMAT](docs/DATA_FORMAT.md) | how the export HTML is structured |
| [DOWNLOAD_LOGIC](docs/DOWNLOAD_LOGIC.md) | post checks, media choice, validation, resume, pacing |
| [WEBVIEW_VERIFICATION](docs/WEBVIEW_VERIFICATION.md) | 9GAG window, captcha flow, login, security, sound |
| [ANONYMIZATION](docs/ANONYMIZATION.md) | what Anonymize removes and how it's checked |
| [ARCHITECTURE](docs/ARCHITECTURE.md) | code layout, commands, events, building |
| [UI](docs/UI.md) | screens |
| [TESTING](docs/TESTING.md) | what was tested and known limits |

## License

[AGPL-3.0-or-later](LICENSE). Use it, fork it, improve it — if you distribute a modified version (or run it as a service), share your source under the same license.

## Privacy

Your export contains your email and IP addresses. `.gitignore` keeps exports, downloads, `webview-data/` and `settings.json` out of git — please don't commit them anywhere either.

---

## 🇹🇷 Türkçe

**9GAG veri dökümün aslında koca bir link listesi. Bu uygulama onu gerçek bir meme arşivine çeviriyor — postlar silinmeden önce.**

> Resmi olmayan, hayran yapımı bir araçtır. 9GAG ile bir bağlantısı yoktur.

9GAG'den kişisel verilerini istediğinde `Your 9GAG data.html` gelir: yüklediğin, kaydettiğin, upvote/downvote verdiğin ve yorum yaptığın binlerce postun linki — ama tek bir resim ya da video yok. Bu Windows uygulaması o listeyi tek tek dolaşır, hâlâ yayında olan postların medyasını bilgisayarına indirir.

**Neler yapıyor?**
- Dökümü okur, içinde ne olduğunu gösterir
- **Uploads, Saved, Upvotes, Downvotes** ve istersen **yorum yaptığın** postların resim/videolarını indirir
- **Kaldığı yerden devam eder** — inenleri tekrar indirmez
- 9GAG **CAPTCHA** çıkarırsa uygulamanın 9GAG penceresinde sen çözersin, indirme devam eder (bot korumasını kandırmaya çalışmaz)
- NSFW postlar için isteğe bağlı **9GAG girişi** (şifreni 9GAG'in kendi sayfasına yazarsın, uygulama görmez)
- Paylaşmadan önce dökümü **anonimleştirir** (e-posta, IP'ler, kullanıcı adı… silinir)
- **Hız ayarı** (− / +), ses kapalı, pencereler istediğin monitörde
- Windows dilin Türkçeyse arayüz Türkçe, değilse İngilizce

**İndir:** [Releases](../../releases/latest) sayfasından `9gag-indirici.exe` — kurulum yok, tek dosya. Windows 10/11 + WebView2 (neredeyse her bilgisayarda kurulu) gerekir.

> **"Windows bilgisayarınızı korudu"** uyarısı çıkarsa: exe imzalı değil (imza paralı 😅). **Ek bilgi → Yine de çalıştır** de. Her sürümde doğrulama için `.sha256` dosyası var, kaynak kod da burada.

**Kullanım:**
1. 9GAG'den kişisel verilerinin bir kopyasını iste, `Your 9GAG data.html` gelecek.
2. Exe'yi o dosyanın yanına koy (ya da HTML'i pencereye sürükle / "Dosya seç…").
3. **İndir → kategorileri işaretle → Başlat.** Varsayılan hızda dakikada ~20 post; birkaç bin upvote birkaç saat sürer.
4. **CAPTCHA çıktı mı?** Sıra sende — 9GAG penceresinde çöz, gerisi otomatik.
5. Dosyalar exe'nin yanındaki `uploads\`, `saved\`, `upvotes\`, `downvotes\`, `comments\` klasörlerine iner; her klasörde Excel'de açılan bir `index.csv` var.

**Ban yer miyim?** Postları tek tek, arada bekleyerek ve dürüst bir User-Agent ile çeker. Hızı 8–16×'e çıkarırsan hız sınırı ve CAPTCHA ihtimali artar. 🐌

**Verilerim nerede?** Sadece senin bilgisayarında, exe'nin yanında. Hiçbir yere yüklenmez. "Tarayıcı profilini sıfırla" uygulamanın çerezlerini ve oturumlarını siler.

### Ayarlar ve komut satırı

**Dil:** Arayüz Windows görüntüleme diline göre seçilir: Türkçe Windows'ta Türkçe, diğer dillerde İngilizce. Dili zorlamak için exe'yi başlatmadan önce `NINEGAG_LANG` ortam değişkenini `tr` ya da `en` yap:

```powershell
# PowerShell, sadece bu pencere için
$env:NINEGAG_LANG = "en"; .\9gag-indirici.exe
```

```bat
:: ingilizce-baslat.bat, exe'nin yanına koy ve çift tıkla
@echo off
set "NINEGAG_LANG=en"
start "" "%~dp09gag-indirici.exe"
```

```bat
:: Kalıcı olarak (yeni açılan programlarda geçerli olur)
setx NINEGAG_LANG en
:: geri almak için
reg delete HKCU\Environment /v NINEGAG_LANG /f
```

| Komut / değişken | Ne yapar |
|---|---|
| `9gag-indirici.exe` | Exe'nin yanında `Your 9GAG data.html` (ya da `*9GAG*data*.html`) arar |
| `9gag-indirici.exe "D:\yedek\Your 9GAG data.html"` | O dosyayı açar (`.html`/`.htm` ile biten ilk argüman). HTML'i exe'nin üstüne sürüklemek de aynı işi yapar |
| `NINEGAG_LANG=tr\|en` | Arayüz dilini zorlar |
| `NINEGAG_BASE_DIR=<klasör>` | İndirmeler, `settings.json` ve tarayıcı profili exe'nin yanı yerine bu klasöre gider |
| `NINEGAG_DEBUG_PORT=<port>` | **Sadece geliştirici derlemelerinde** WebView2 uzaktan hata ayıklama portunu açar (sürüm exe'si yok sayar) |

**`settings.json`** (exe'nin yanında, uygulama kapalıyken elle düzenlenebilir):

| Anahtar | Değerler | Karşılığı |
|---|---|---|
| `monitor` | `1` = ana ekran, `2`, `3`… = diğerleri, soldan sağa | İndirme ekranındaki "Pencereleri bu ekranda aç". Ayarlanmamışsa: 2+ ekran varsa 2. ekran, yoksa 1 |
| `speed` | `0.125` … `16`, en yakın 2'nin kuvvetine yuvarlanır (`1` = varsayılan, dakikada ~20 post) | **−** / **+** butonları |
| `intro_seen` | `true` / `false` | `false` yaparsan karşılama ekranı bir sonraki açılışta yine gelir (ya da **?**'e bas) |

**Kısayollar:** Bilgi ekranında `Enter` = İndir, kategori seçiminde `Esc` = Geri, "dosya bulunamadı" ekranında `Ctrl+O` = Dosya seç.

**Exe'nin yanındaki dosyalar:** kategori klasörleri (her birinde `index.csv`, satırı ya da dosyayı silersen bir sonraki çalıştırmada yeniden iner), `webview-data\` (9GAG penceresinin çerezleri ve girişi; silersen ya da **Tarayıcı profilini sıfırla** dersen çıkış yapılır), `settings.json` ve **Anonimleştir** ile oluşan `Your 9GAG data_anon.html` (orijinal dosyaya dokunulmaz).

Teknik dokümanlar (İngilizce) yukarıdaki tabloda. Lisans: [AGPL-3.0-or-later](LICENSE).
