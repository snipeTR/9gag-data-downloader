// 9GAG penceresine her sayfa yüklenişinde eklenen betik.
// Görevi sadece sayfanın durumunu Rust'a bildirmek: post verisi, 404, doğrulama, giriş durumu.
// Hiçbir şeye tıklamaz, CAPTCHA'ya dokunmaz. Bkz. docs/WEBVIEW_DOGRULAMA.md §5.
(function () {
  "use strict";
  if (window.top !== window) return;

  // Ses/otomatik oynatma yedeği (asıl koruma: WebView2 --mute-audio bayrağı).
  // Sayfadaki hiçbir video/ses oynamaz; medya zaten CDN'den ayrıca indiriliyor.
  try {
    var hush = function (m) {
      try { m.muted = true; m.volume = 0; m.autoplay = false; m.pause(); } catch (e) { /* yoksay */ }
    };
    HTMLMediaElement.prototype.play = function () { hush(this); return Promise.resolve(); };
    document.addEventListener("play", function (e) { if (e.target instanceof HTMLMediaElement) hush(e.target); }, true);
    new MutationObserver(function () {
      var list = document.querySelectorAll("video, audio");
      for (var i = 0; i < list.length; i++) hush(list[i]);
    }).observe(document, { childList: true, subtree: true });
  } catch (e) { /* yoksay */ }

  var host = location.hostname;
  if (host !== "9gag.com" && !/\.9gag\.com$/.test(host)) return;

  function send(payload) {
    try {
      window.__TAURI_INTERNALS__.invoke("ninegag_report", { payload: payload });
    } catch (e) { /* IPC yoksa sessizce geç */ }
  }

  var m = location.pathname.match(/^\/gag\/([A-Za-z0-9_-]+)/);
  var expectedId = m ? m[1] : null;

  // Giriş durumu tahmini: true / false / null (bilinmiyor).
  // Gerçek sayfada doğrulandı (2026-11-27):
  //  - Misafir: üst menüde GÖRÜNÜR "Sign Up/Log In" (a[href="/signup"]); avatar alanı javascript:void(0).
  //  - Girişli: aynı bağlantı DOM'da durur ama GİZLİDİR; avatar alanı /u/<kullanıcı> profiline bağlanır.
  function visible(e) {
    return !!(e && (e.offsetWidth || e.offsetHeight || e.getClientRects().length));
  }
  function detectLogin() {
    try {
      if (/^\/(login|signup)/.test(location.pathname)) return null;
      var avatars = document.querySelectorAll('a.avatar-container[href^="/u/"]');
      for (var i = 0; i < avatars.length; i++) if (visible(avatars[i])) return true;
      var guests = document.querySelectorAll('a[href="/signup"], a[href="/login"], a[href^="/login?"]');
      for (var j = 0; j < guests.length; j++) if (visible(guests[j])) return false;
      return null;
    } catch (e) { return null; }
  }

  function isChallenge() {
    var t = document.title || "";
    if (/just a moment|attention required|bir dakika|un instant|einen moment/i.test(t)) return true;
    return !!document.querySelector(
      '#challenge-form, #challenge-stage, .cf-turnstile, iframe[src*="challenges.cloudflare.com"], ' +
      '.g-recaptcha, .h-captcha, script[src*="/cdn-cgi/challenge-platform/h/"]'
    );
  }

  function navStatus() {
    try {
      var n = performance.getEntriesByType("navigation")[0];
      return (n && n.responseStatus) || 0;
    } catch (e) { return 0; }
  }

  function pickPost(p) {
    var out = {
      id: p.id, title: p.title, type: p.type, nsfw: p.nsfw,
      creationTs: p.creationTs, images: p.images
    };
    if (p.article && p.article.blocks) out.article = { blocks: p.article.blocks };
    return out;
  }

  var sent = false;
  function evaluate(final) {
    if (sent) return true;
    var cfg = window._config;
    var post = cfg && cfg.data && cfg.data.post;
    if (expectedId && post && post.id) {
      sent = true;
      send({ kind: "post", expectedId: expectedId, loggedIn: detectLogin(), post: pickPost(post), url: location.href });
      return true;
    }
    if (expectedId && (navStatus() === 404 || /\b404\b/.test(document.title || ""))) {
      sent = true;
      send({ kind: "not_found", expectedId: expectedId, loggedIn: detectLogin(), url: location.href });
      return true;
    }
    if (isChallenge()) {
      sent = true;
      send({ kind: "challenge", expectedId: expectedId, url: location.href });
      return true;
    }
    if (final && expectedId) {
      sent = true;
      send({ kind: "unknown", expectedId: expectedId, title: document.title || "", url: location.href });
      return true;
    }
    return false;
  }

  function statusLater() {
    // Üst menü sayfa yüklendikten sonra çizildiği için giriş durumuna biraz sonra bakılır.
    setTimeout(function () {
      send({ kind: "status", loggedIn: detectLogin(), url: location.href });
    }, 3000);
  }

  function start() {
    statusLater();
    if (evaluate(false)) return;
    var obs = new MutationObserver(function () { if (evaluate(false)) obs.disconnect(); });
    obs.observe(document.documentElement, { childList: true, subtree: true });
    setTimeout(function () { obs.disconnect(); evaluate(true); }, 20000);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", start);
  } else {
    start();
  }
})();
