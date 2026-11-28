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

Teknik dokümanlar (İngilizce) yukarıdaki tabloda. Lisans: [AGPL-3.0-or-later](LICENSE).
