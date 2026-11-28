# 9GAG Data Downloader 🏛️

**Your 9GAG data export is just a giant list of links. This turns it into an actual meme archive — before the posts vanish.**

[🇹🇷 Türkçe açıklama aşağıda](#-türkçe)

> Unofficial fan-made tool. Not affiliated with, endorsed by or connected to 9GAG.

> ⚠️ **This is not a fire-and-forget bot.** It's a helper that does the boring clicking for you, but 9GAG may ask you to **log in** or prove you're human (**captcha**) at any point. When that happens the download pauses until *you* deal with it. **Stay near your PC while it runs.**

## Why does this exist?

Try scrolling through your own history on 9GAG, say every post you ever commented on. Keep scrolling... and at some point it just stops. 9GAG doesn't show you everything you've done, no matter how far you scroll.

The full list does exist, though. In 9GAG go to **Settings → Privacy & Safety → Request my data**. A while later you get an email with your data as a single file: **`Your 9GAG data.html`**.

That file has *everything* you've done on 9GAG, but only as raw links. Thousands of them, with no pictures, no videos and often no meaningful title. Clicking through it by hand is a pain, and you never know what's behind a link until you open it.

This app turns that list into folders of actual memes on your PC. You pick what you want: only the posts you commented on, only your upvotes, or everything. Each category gets its own folder.

## What's inside your 9GAG data export

| Section | What it contains |
|---|---|
| **Account** | Account ID, username, **email address**, account creation date, verified status, whether Google/Facebook/Apple login is linked, full name, status, hometown, gender, birthday, bio, last location, last active time, device ID (many of these are empty or `N/A`) |
| **Uploads** | Every post you uploaded: time, link, title |
| **Saved** | Every post you saved: time, link, title |
| **Upvotes** | Every post you upvoted: time, link, title. Usually the biggest list by far |
| **Downvotes** | Every post you downvoted: time, link, title |
| **Comments** | Time and a link to every comment you wrote. **The comment text itself is not included**, only which post it was on |
| **IP Addresses** | **IP addresses** with timestamps. They match your upload times, so they show where your uploads were made from |
| Legal notes, "Recommendation System Data" | General text, nothing specific to you |

There are no images or videos in it, just text and links. Because the file contains your email and IP addresses, **treat it like a password: don't post it publicly.** Use the app's **Anonymize** button first if you want to share it.

## Features

**Reading your export**
- 📋 Shows your account info (email masked until you click "show"), how many posts are in each category, the first and last date of each, and how many you've already downloaded
- 🔎 Finds the export next to the exe by itself. Otherwise you can drag & drop it, pick it with "Choose file…" or choose from a list when there are several
- ❗ Clear messages when the file is missing or isn't a 9GAG export

**Downloading**
- ☑️ Pick categories one by one: **Uploads, Saved, Upvotes, Downvotes, Comments** (Comments is unticked by default, since it's often huge). Each one shows an estimated time
- 📁 One folder per category, next to the exe
- 🔍 Checks every post first: still alive → download, deleted → marked as deleted, nothing to grab
- 🎞️ Saves the best version: the video for animated/video posts, the largest image otherwise
- ✅ Validates every file (server type **and** the file's actual bytes), so no HTML error pages saved as `.jpg` and no half-finished files. Wrong extensions get fixed
- 🗓️ File names start with the date you uploaded/saved/voted/commented (`2020-05-05_aXXXXXX.mp4`), so they sort nicely
- 📊 An `index.csv` in every folder (opens in Excel): post, title, status (downloaded / deleted / login needed / no media / error / skipped), file names, post date
- 🔁 **Resumes** where it stopped: already downloaded posts are skipped. Stop any time, nothing is lost
- ♻️ **"Retry errors / login-needed"** button on the summary screen tries only what failed or needed a login

**Speed and waiting**
- 🐢🐇 **− / +** buttons: each **+** doubles the speed, each **−** halves it (⅛× … 16×). Works live during a download. Default ≈ 20 posts per minute
- ⏳ A pause with a bit of randomness between posts, and it backs off when 9GAG says "slow down"
- 📈 Live progress: bar per category, current file size, counters, posts in the last minute and a log of recent events

**Captcha and login (you're in charge)**
- 🧑‍⚖️ **Captcha:** the app's 9GAG window jumps to the front and a banner tells you what's going on. You solve it, the download continues on its own. Or you choose **Wait 10 min** / **Try now**. The app never tries to trick or bypass bot protection
- 🔒 **Login:** some NSFW posts may only show media to logged-in users. **Log in to 9GAG** opens 9GAG's *own* login page in the app's window. The app never sees your password, and the login is remembered for next time
- 🌐 **Connection modes:** *Auto* starts with fast plain requests and switches to the 9GAG window when needed. *Always use the 9GAG window* is slower but always uses your logged-in session

**Privacy and comfort**
- 🕶️ **Anonymize:** writes `Your 9GAG data_anon.html` with your email, IPs, username, etc. removed. Your original file stays untouched, and you can pick which file to anonymize
- 🧹 **Reset browser profile:** wipes the app's cookies, cache and logins
- 🔇 Sound muted and video autoplay off in the 9GAG window
- 🖥️ Pick which monitor the windows open on
- 🌗 Light/dark theme follows Windows, 🇬🇧🇹🇷 English or Turkish UI follows your Windows language
- 💾 Single portable exe, no installer. Everything stays on your PC, nothing is uploaded anywhere

## Download

Grab `9gag-indirici.exe` from **[Releases](../../releases/latest)** — a single portable exe, no installer.

Needs Windows 10/11 with the WebView2 runtime (already there on almost every PC).

> **"Windows protected your PC"?** The exe isn't code-signed (that costs money 😅), so SmartScreen may complain.
> Click **More info → Run anyway**. Every release ships with a `.sha256` file if you want to verify it, and the source is right here.

## How to use

1. **Get your data:** on 9GAG, **Settings → Privacy & Safety → Request my data**. Save the `Your 9GAG data.html` you get by email.
2. **Put the exe next to it** (or drag the HTML onto the window / use "Choose file…").
3. **Download → tick categories → Start.** At default speed it's ~20 posts per minute, so a few thousand upvotes take a few hours. Keep the app where you can see it.
4. **Captcha or login popped up?** That's your cue: deal with it in the 9GAG window and the rest is automatic. Until you do, the download waits.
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

> ⚠️ **Bu bir otomatik indirme botu değildir.** Sıkıcı tıklama işini senin yerine yapıp işini hızlandıran bir yardımcıdır. 9GAG herhangi bir anda **giriş yapmanı** ya da insan olduğunu kanıtlamanı (**CAPTCHA**) isteyebilir. O zaman indirme sen ilgilenene kadar bekler. **Uygulama çalışırken lütfen başında ol.**

### Neden var?

9GAG'de kendi geçmişinde gezmeyi dene, mesela yorum yaptığın tüm postlar. Sayfayı aşağı kaydır, kaydır... bir noktada liste bitiyor. Ne kadar kaydırırsan kaydır, yaptığın her şeyi göremiyorsun.

Ama tam liste aslında var. 9GAG'de **Settings → Privacy & Safety → Request my data** butonuna basınca bir süre sonra e-posta adresine tek bir dosya gelir: **`Your 9GAG data.html`**.

Bu dosyada 9GAG'de yaptığın *her şey* var, ama sadece link olarak. Binlerce link; resim yok, video yok, çoğu zaman anlamlı bir başlık bile yok. Elle tek tek açıp gezmek zor ve zahmetli, hangi linkin arkasında ne olduğunu açmadan bilemiyorsun.

Bu uygulama o listeyi bilgisayarında gerçek meme klasörlerine çevirir. Ne istediğini sen seçersin: sadece yorum yaptıklarını, sadece beğendiklerini ya da hepsini. Her kategori ayrı bir klasöre iner.

### Veri dosyasının içinde ne var?

| Bölüm | İçeriği |
|---|---|
| **Account** | Hesap ID'si, kullanıcı adı, **e-posta adresi**, hesap açılış tarihi, doğrulanmış mı, Google/Facebook/Apple girişi bağlı mı, ad soyad, durum, memleket, cinsiyet, doğum günü, biyografi, son konum, son aktif zaman, cihaz ID'si (çoğu boş ya da `N/A` olabilir) |
| **Uploads** | Yüklediğin her post: zaman, link, başlık |
| **Saved** | Kaydettiğin her post: zaman, link, başlık |
| **Upvotes** | Upvote verdiğin her post: zaman, link, başlık. Genelde açık ara en uzun liste |
| **Downvotes** | Downvote verdiğin her post: zaman, link, başlık |
| **Comments** | Yazdığın her yorumun zamanı ve linki. **Yorumun metni yok**, sadece hangi postta olduğu var |
| **IP Addresses** | Zamanlarıyla birlikte **IP adreslerin**. Yükleme zamanlarınla birebir eşleşiyor, yani yüklemeleri nereden yaptığını gösteriyor |
| Yasal notlar, "Recommendation System Data" | Genel metin, sana özel bir şey yok |

İçinde resim ya da video yok, sadece yazı ve link var. E-postan ve IP adreslerin olduğu için **bu dosyaya şifre gibi davran, herkese açık bir yere koyma.** Paylaşman gerekirse önce uygulamadaki **Anonimleştir** butonunu kullan.

### Özellikler

**Dosyayı okuma**
- 📋 Hesap bilgilerini (e-posta "göster"e basana kadar gizli), her kategoride kaç post olduğunu, ilk ve son tarihleri ve kaçını zaten indirdiğini gösterir
- 🔎 Dosyayı exe'nin yanında kendisi bulur. Bulamazsa sürükle-bırak, "Dosya seç…" ya da birden fazla dosya varsa listeden seçme
- ❗ Dosya yoksa ya da 9GAG dökümü değilse anlaşılır mesaj

**İndirme**
- ☑️ Kategorileri tek tek seç: **Uploads, Saved, Upvotes, Downvotes, Comments** (Comments genelde çok büyük olduğu için başta işaretsiz). Her birinin yanında tahmini süre yazar
- 📁 Her kategoriye exe'nin yanında ayrı klasör
- 🔍 Her postu önce kontrol eder: yayındaysa indirir, silinmişse "silinmiş" diye işaretler
- 🎞️ En iyi sürümü kaydeder: hareketli/video postlarda videoyu, diğerlerinde en büyük resmi
- ✅ Her dosyayı doğrular (sunucunun söylediği tür **ve** dosyanın gerçek içeriği): `.jpg` diye kaydedilmiş HTML hata sayfası ya da yarım dosya kalmaz, yanlış uzantı düzeltilir
- 🗓️ Dosya adları yükleme/kaydetme/oy/yorum tarihiyle başlar (`2020-05-05_aXXXXXX.mp4`), güzelce sıralanır
- 📊 Her klasörde Excel'de açılan bir `index.csv`: post, başlık, durum (indirildi / silinmiş / giriş gerekli / medya yok / hata / atlandı), dosya adları, post tarihi
- 🔁 **Kaldığı yerden devam eder**, inenleri tekrar indirmez. İstediğin an durdurabilirsin, hiçbir şey kaybolmaz
- ♻️ Özet ekranındaki **"Hataları / giriş isteyenleri yeniden dene"** butonu sadece hata verenleri ve giriş gerekenleri tekrar dener

**Hız ve bekleme**
- 🐢🐇 **− / +** butonları: her **+** hızı 2 katına çıkarır, her **−** yarıya indirir (⅛× … 16×). İndirme sürerken de çalışır. Varsayılan hızda dakikada ~20 post
- ⏳ Postlar arasında biraz rastgele bir bekleme var. 9GAG "yavaşla" derse kendiliğinden yavaşlar
- 📈 Canlı ilerleme: kategori başına çubuk, inen dosyanın boyutu, sayaçlar, son 1 dakikadaki post sayısı ve son olayların listesi

**CAPTCHA ve giriş (kontrol sende)**
- 🧑‍⚖️ **CAPTCHA:** uygulamanın 9GAG penceresi öne gelir, bir uyarı ne olduğunu anlatır. Sen çözersin, indirme kendiliğinden devam eder. İstersen **10 dk bekle** ya da **Şimdi dene**. Uygulama bot korumasını kandırmaya ya da atlatmaya çalışmaz
- 🔒 **Giriş:** bazı NSFW postlar medyayı sadece giriş yapmış kullanıcılara gösterebilir. **9GAG'e giriş yap** butonu uygulamanın penceresinde 9GAG'in *kendi* giriş sayfasını açar. Uygulama şifreni görmez, giriş bir sonraki açılışta da hatırlanır
- 🌐 **Bağlantı modları:** *Otomatik* hızlı düz isteklerle başlar, gerekince 9GAG penceresine geçer. *Her zaman 9GAG penceresi* daha yavaştır ama her zaman giriş yapılmış oturumu kullanır

**Gizlilik ve rahatlık**
- 🕶️ **Anonimleştir:** e-posta, IP'ler, kullanıcı adı vb. silinmiş bir `Your 9GAG data_anon.html` oluşturur. Orijinal dosyaya dokunmaz, hangi dosyanın anonimleştirileceğini seçebilirsin
- 🧹 **Tarayıcı profilini sıfırla:** uygulamanın çerezlerini, önbelleğini ve oturumlarını siler
- 🔇 9GAG penceresinde ses kapalı, videolar kendiliğinden oynamaz
- 🖥️ Pencerelerin hangi monitörde açılacağını seç
- 🌗 Açık/koyu tema Windows'a uyar, 🇹🇷🇬🇧 Windows dilin Türkçeyse arayüz Türkçe, değilse İngilizce
- 💾 Tek dosya, kurulum yok. Her şey bilgisayarında kalır, hiçbir yere yüklenmez

**İndir:** [Releases](../../releases/latest) sayfasından `9gag-indirici.exe` — kurulum yok, tek dosya. Windows 10/11 + WebView2 (neredeyse her bilgisayarda kurulu) gerekir.

> **"Windows bilgisayarınızı korudu"** uyarısı çıkarsa: exe imzalı değil (imza paralı 😅). **Ek bilgi → Yine de çalıştır** de. Her sürümde doğrulama için `.sha256` dosyası var, kaynak kod da burada.

**Kullanım:**
1. 9GAG'de **Settings → Privacy & Safety → Request my data**. E-postayla gelen `Your 9GAG data.html` dosyasını kaydet.
2. Exe'yi o dosyanın yanına koy (ya da HTML'i pencereye sürükle / "Dosya seç…").
3. **İndir → kategorileri işaretle → Başlat.** Varsayılan hızda dakikada ~20 post, birkaç bin upvote birkaç saat sürer. Uygulamayı görebileceğin bir yerde tut.
4. **CAPTCHA ya da giriş mi çıktı?** Sıra sende: 9GAG penceresinde hallet, gerisi otomatik. Sen halledene kadar indirme bekler.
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
