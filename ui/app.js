// 9GAG Data Downloader — UI. No framework; uses the Tauri global API (withGlobalTauri).
// Texts come from i18n.js (t / num / applyI18n).
"use strict";

const T = window.__TAURI__;
const invoke = T.core.invoke;
const listen = T.event.listen;

const $ = (id) => document.getElementById(id);
const el = (tag, props = {}, ...kids) => {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (k === "class") e.className = v;
    else if (k === "text") e.textContent = v;
    else if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
    else if (v !== undefined && v !== null && v !== false) e.setAttribute(k, v === true ? "" : v);
  }
  for (const k of kids) if (k != null) e.append(k);
  return e;
};

const CAT_TITLES = { uploads: "Uploads", saved: "Saved", upvotes: "Upvotes", downvotes: "Downvotes", comments: "Comments" };
const DEFAULT_ON = new Set(["uploads", "saved", "downvotes"]);
const REDACTED = "[REDACTED]";
// Measured at 1×: ~20 posts/min → ~3 s per post (HTTP); the 9GAG window is slower.
const SEC_PER_POST_HTTP = 3, SEC_PER_POST_WEB = 5;

const S = {
  summary: null,
  login: null,
  emailVisible: false,
  lastJob: null, // {mode, opts}
  progress: null,
  waitTimer: null,
  speed: 1,
  doneTimes: [], // timestamps of processed (non-skipped) posts
};

// ---------- helpers ----------

function show(id) {
  for (const s of document.querySelectorAll(".screen")) s.hidden = s.id !== id;
  window.scrollTo(0, 0);
}

function toast(msg, ms = 4000) {
  const x = $("toast");
  x.textContent = msg;
  x.hidden = false;
  clearTimeout(toast._t);
  toast._t = setTimeout(() => (x.hidden = true), ms);
}

function errText(e) {
  return typeof e === "string" ? e : (e && e.message) || JSON.stringify(e);
}

function modal(title, body, buttons) {
  return new Promise((resolve) => {
    $("modal-title").textContent = title;
    const b = $("modal-body");
    b.replaceChildren();
    if (typeof body === "string") b.append(el("p", { text: body }));
    else b.append(body);
    const a = $("modal-actions");
    a.replaceChildren();
    for (const [label, value, cls] of buttons) {
      a.append(el("button", { class: cls || "", text: label, onclick: () => { $("modal").hidden = true; resolve(value); } }));
    }
    $("modal").hidden = false;
  });
}

function fmtBytes(n) {
  if (n == null) return "?";
  if (n < 1024) return n + " B";
  if (n < 1048576) return num(n / 1024, 0) + " KB";
  return num(n / 1048576, 1) + " MB";
}

function fmtDuration(sec) {
  if (sec < 90) return t("dur_s", { n: Math.max(1, Math.round(sec)) });
  if (sec < 5400) return t("dur_m", { n: Math.round(sec / 60) });
  return t("dur_h", { n: num(sec / 3600, 1) });
}

function loginText(v) {
  return v === true ? t("login_yes") : v === false ? t("login_no") : t("login_unknown");
}

function maskEmail(v) {
  const at = v.indexOf("@");
  if (at < 1) return "***";
  return v[0] + "***" + v.slice(at);
}

// ---------- intro / help ----------

function showIntro() {
  const body = el("div", { class: "intro" },
    el("p", { text: t("intro_lead") }),
    el("h3", { text: t("intro_how") }),
    el("ol", {}, ...["intro_s1", "intro_s2", "intro_s3", "intro_s4"].map((k) => el("li", { text: t(k) }))),
    el("h3", { text: t("intro_tips") }),
    el("ul", {}, ...["intro_t1", "intro_t2", "intro_t3", "intro_t4"].map((k) => el("li", { text: t(k) }))));
  return modal(t("intro_title"), body, [[t("intro_ok"), true, "primary"]]).then(() =>
    invoke("set_intro_seen", { seen: true }).catch(() => {}));
}

// ---------- start / file ----------

async function init() {
  let info = { lang: "en", intro_seen: true };
  try { info = await invoke("app_info"); } catch (_) { /* ignore */ }
  applyI18n(info.lang);
  wire();
  try {
    const r = await invoke("initial_state");
    if (r.tur === "loaded") renderInfo(r.summary);
    else if (r.tur === "multiple") renderChoose(r.paths);
    else {
      $("missing-dir").textContent = r.searched;
      if (r.tur === "invalid") showMissingError(r.error);
      show("s-missing");
    }
  } catch (e) {
    $("missing-dir").textContent = "?";
    showMissingError(errText(e));
    show("s-missing");
  }
  if (!info.intro_seen) showIntro();
}

function showMissingError(msg) {
  const p = $("missing-error");
  p.textContent = "✖ " + msg;
  p.hidden = false;
}

async function loadPath(path) {
  try {
    const s = await invoke("load_export", { path });
    $("missing-error").hidden = true;
    renderInfo(s);
  } catch (e) {
    if (!$("s-info").hidden) toast("✖ " + errText(e), 6000);
    else {
      showMissingError(errText(e));
      show("s-missing");
    }
  }
}

async function pickHtml() {
  const p = await invoke("plugin:dialog|open", {
    options: { multiple: false, directory: false, filters: [{ name: "HTML", extensions: ["html", "htm"] }] },
  });
  return p ? (typeof p === "string" ? p : p.path || p[0]) : null;
}

async function pickFile() {
  try {
    const p = await pickHtml();
    if (p) loadPath(p);
  } catch (e) {
    toast(t("dialog_failed") + errText(e));
  }
}

function renderChoose(paths) {
  $("choose-list").replaceChildren(
    ...paths.map((p) => el("li", {}, el("button", { text: p.split(/[\\/]/).pop(), title: p, onclick: () => loadPath(p) })))
  );
  show("s-choose");
}

// ---------- info screen ----------

function renderInfo(s) {
  S.summary = s;
  S.login = s.login;
  $("info-file").textContent = s.file_name;
  $("info-anon").hidden = !s.is_anon;

  const w = $("info-warnings");
  w.hidden = !s.warnings.length;
  w.replaceChildren(...s.warnings.slice(0, 5).map((x) => el("div", { text: "⚠ " + x })));

  $("account").replaceChildren(
    ...s.account.map(([k, v]) => {
      let cell;
      if (v === REDACTED) cell = el("td", { class: "redacted", text: v });
      else if (k === "Email" && v) {
        cell = el("td", {},
          el("span", { text: S.emailVisible ? v : maskEmail(v) }), " ",
          el("button", { class: "link", text: S.emailVisible ? t("hide") : t("show"),
            onclick: () => { S.emailVisible = !S.emailVisible; renderInfo(S.summary); } }));
      } else cell = el("td", { text: v || "–" });
      return el("tr", {}, el("td", { text: k }), cell);
    })
  );

  $("cats").replaceChildren(
    ...s.categories.map((c) =>
      el("tr", {},
        el("td", { text: c.title }),
        el("td", { class: "num", text: c.key === "comments" ? t("posts_n", { n: c.count, u: c.units }) : String(c.count) }),
        el("td", { text: c.first || "–" }),
        el("td", { text: c.last || "–" }),
        el("td", { class: "num", text: String(c.downloaded) })))
  );

  $("ip-count").textContent = s.ips.length ? t("ips_distinct", { n: s.ips.length, u: s.unique_ips }) : "0";
  $("btn-ips").hidden = !s.ips.length;
  $("btn-ips").textContent = t("show");
  const ips = $("ips");
  ips.hidden = true;
  ips.replaceChildren(
    el("thead", {}, el("tr", {}, el("th", { text: t("th_ip") }), el("th", { text: t("th_time") }))),
    el("tbody", {}, ...s.ips.map((i) => el("tr", {}, el("td", { text: i.ip }), el("td", { text: i.time }))))
  );
  show("s-info");
}

async function anonymizeFlow() {
  // Source: the loaded export (unless it's already anonymized), or any other file.
  let source = S.summary && !S.summary.is_anon ? S.summary.file_path : null;
  const srcText = el("code", { text: source || t("anon_none") });
  const pickBtn = el("button", { class: "ghost", text: t("choose_other"), onclick: async () => {
    try {
      const p = await pickHtml();
      if (p) { source = p; srcText.textContent = p; }
    } catch (e) { toast(t("dialog_failed") + errText(e)); }
  } });
  const body = el("div", {},
    el("p", {}, t("anon_source") + " ", srcText),
    el("div", { class: "row" }, pickBtn),
    el("p", { text: t("anon_body") }),
    el("ul", {}, el("li", { text: t("anon_l1") }), el("li", { text: t("anon_l2") }), el("li", { text: t("anon_l3") })),
    el("p", { class: "muted", text: t("anon_note") }));
  if (!(await modal(t("anon_title"), body, [[t("cancel"), false], [t("anonymize"), true, "primary"]]))) return;
  if (!source) return toast(t("anon_pick_first"));

  let r;
  try {
    r = await invoke("anonymize_export", { overwrite: false, path: source });
    if (r.tur === "exists") {
      const ok = await modal(t("anon_exists_title"), t("anon_exists", { p: r.output_path }),
        [[t("cancel"), false], [t("overwrite"), true, "primary"]]);
      if (!ok) return;
      r = await invoke("anonymize_export", { overwrite: true, path: source });
    }
  } catch (e) {
    return modal(t("anon_failed"), errText(e), [[t("close"), null]]);
  }
  const res = el("div", {},
    el("p", {}, t("saved_to"), el("code", { text: r.output_path })),
    el("p", { text: t("anon_result", { a: r.redacted_keys.length, b: r.removed_ip_rows }) }),
    ...r.warnings.map((w) => el("p", { class: "muted", text: "⚠ " + w })));
  if (await modal(t("anon_done"), res, [[t("close"), false], [t("load_new"), true, "primary"]])) {
    loadPath(r.output_path);
  }
}

async function resetProfileFlow() {
  const ok = await modal(t("reset_title"), t("reset_body"), [[t("cancel"), false], [t("reset"), true, "primary"]]);
  if (!ok) return;
  try {
    await invoke("reset_browser_profile");
    toast(t("reset_done"));
  } catch (e) {
    toast("✖ " + errText(e), 6000);
  }
}

// ---------- select screen ----------

function renderSelect() {
  const s = S.summary;
  $("sel-cats").replaceChildren(
    ...s.categories.map((c) => {
      const disabled = c.units === 0;
      const meta = c.key === "comments"
        ? t("cat_meta_comments", { n: c.units })
        : t("cat_meta", { n: c.units, a: fmtDuration(c.units * SEC_PER_POST_HTTP), b: fmtDuration(c.units * SEC_PER_POST_WEB) });
      return el("label", { class: disabled ? "disabled" : "" },
        el("input", { type: "checkbox", value: c.key, disabled, checked: !disabled && DEFAULT_ON.has(c.key) }),
        el("span", {}, el("b", { text: c.title }), " ", el("span", { class: "meta", text: meta })));
    })
  );
  $("sel-target").textContent = s.base_dir;
  renderLogin();
  renderMonitors();
  show("s-select");
}

async function renderMonitors() {
  const sel = $("opt-monitor");
  try {
    const m = await invoke("monitors");
    sel.replaceChildren(...m.list.map((x) =>
      el("option", { value: String(x.index), selected: x.index === m.selected,
        text: t("monitor_item", { i: x.index, w: x.width, h: x.height, p: x.primary ? t("primary") : "" }) })));
    sel.disabled = m.list.length < 2;
  } catch (e) {
    sel.replaceChildren(el("option", { text: "–" }));
    sel.disabled = true;
  }
}

function renderLogin() {
  const txt = loginText(S.login);
  $("login-state").textContent = txt;
  $("p-login").textContent = txt;
  $("login-box").className = "banner " + (S.login === true ? "info" : "warn");
  $("mode-hint").hidden = S.login !== true;
}

function selectedCats() {
  return [...document.querySelectorAll("#sel-cats input:checked")].map((i) => i.value);
}

async function startDownload(categories, retryOnly) {
  const mode = retryOnly && S.lastJob ? S.lastJob.mode : document.querySelector('input[name="mode"]:checked').value;
  const opts = retryOnly && S.lastJob ? S.lastJob.opts
    : { show_always: $("opt-show").checked, offscreen: $("opt-offscreen").checked };
  try {
    resetProgress(mode);
    show("s-progress");
    await invoke("start_download", { categories, mode, retryOnly, opts });
    S.lastJob = { mode, opts };
  } catch (e) {
    toast("✖ " + errText(e), 6000);
    show(S.summary ? "s-select" : "s-info");
  }
}

// ---------- speed ----------

const SPEED_MIN = 0.125, SPEED_MAX = 16, BASE_WAIT_S = 1.25; // base wait ~1–1.5 s

function fmtSpeed(f) {
  const map = { 0.125: "⅛×", 0.25: "¼×", 0.5: "½×" };
  return map[f] || f + "×";
}

function renderSpeed() {
  $("sp-val").textContent = fmtSpeed(S.speed);
  $("sp-minus").disabled = S.speed <= SPEED_MIN;
  $("sp-plus").disabled = S.speed >= SPEED_MAX;
  $("sp-warn").hidden = S.speed < 4;
  const wait = num(BASE_WAIT_S / S.speed, S.speed >= 4 ? 2 : 1);
  const now = Date.now();
  S.doneTimes = S.doneTimes.filter((x) => now - x < 60000);
  const rate = S.doneTimes.length;
  $("sp-info").textContent = t("wait_gap", { s: wait }) + (rate ? t("rate_last_min", { n: rate }) : "");
}

async function changeSpeed(mult) {
  const want = Math.min(SPEED_MAX, Math.max(SPEED_MIN, S.speed * mult));
  try {
    S.speed = await invoke("set_speed", { factor: want });
    S.doneTimes = []; // start measuring the new speed fresh
  } catch (e) {
    toast(errText(e));
  }
  renderSpeed();
}

// ---------- progress ----------

function resetProgress(mode) {
  S.progress = { cats: {}, counts: { indirildi: 0, silinmis: 0, nsfw_giris_gerekli: 0, medya_yok: 0, hata: 0, atlandi: 0 } };
  $("p-mode").textContent = mode === "web_view" ? t("mode_web_now") : t("mode_auto_http");
  $("p-cats").replaceChildren();
  $("p-log").replaceChildren();
  $("p-current").textContent = "–";
  setBytes(0, null);
  for (const id of ["b-challenge", "b-paused", "b-wait", "b-login"]) $(id).hidden = true;
  $("btn-cancel").disabled = false;
  S.doneTimes = [];
  renderCounts();
  renderLogin();
  renderSpeed();
}

function renderCounts() {
  const c = S.progress.counts;
  $("p-counts").replaceChildren(
    ...[["c_downloaded", c.indirildi], ["c_deleted", c.silinmis], ["c_login", c.nsfw_giris_gerekli],
      ["c_nomedia", c.medya_yok], ["c_error", c.hata], ["c_skipped", c.atlandi]]
      .map(([k, v]) => el("span", {}, t(k) + " ", el("b", { text: String(v) }))));
}

function setBytes(got, total) {
  $("p-bytes").style.width = total ? Math.min(100, (got / total) * 100) + "%" : "0";
  $("p-bytes-text").textContent = got ? `${fmtBytes(got)} / ${fmtBytes(total)}` : "";
}

function log(text, cls) {
  const ul = $("p-log");
  ul.prepend(el("li", { class: cls || "", text }));
  while (ul.children.length > 200) ul.lastChild.remove();
}

function catRow(key, total) {
  const bar = el("div", { class: "bar-inner" });
  const label = el("span", { class: "muted", text: `0/${total}` });
  const row = el("div", { class: "cat" }, el("span", { text: CAT_TITLES[key] }), el("div", { class: "bar-outer" }, bar), label);
  S.progress.cats[key] = { total, done: 0, bar, label };
  return row;
}

function updateCat(key, finished) {
  const c = S.progress.cats[key];
  if (!c) return;
  c.bar.style.width = c.total ? (c.done / c.total) * 100 + "%" : "100%";
  c.label.textContent = `${c.done}/${c.total}` + (finished ? " ✔" : "");
}

function startWait(seconds, neden) {
  clearInterval(S.waitTimer);
  const end = Date.now() + seconds * 1000;
  const b = $("b-wait");
  b.hidden = false;
  const tick = () => {
    const left = Math.max(0, Math.round((end - Date.now()) / 1000));
    const mm = String(Math.floor(left / 60)).padStart(2, "0");
    const ss = String(left % 60).padStart(2, "0");
    $("wait-text").textContent = (neden === "mola" ? t("wait_break") : t("wait_retry")) + `${mm}:${ss}`;
    if (left === 0) { clearInterval(S.waitTimer); b.hidden = true; }
  };
  tick();
  S.waitTimer = setInterval(tick, 1000);
}

function stopWait() {
  clearInterval(S.waitTimer);
  $("b-wait").hidden = true;
}

// Internal status keys (stable, from the backend) → log text.
const STATUS_LOG = {
  indirildi: ["✔", "ok"],
  silinmis: ["log_deleted", "bad"],
  nsfw_giris_gerekli: ["log_nsfw", ""],
  medya_yok: ["log_nomedia", ""],
  hata: ["log_error", "bad"],
};

function onEvent(ev) {
  const p = S.progress;
  if (!p) return;
  switch (ev.tur) {
    case "basladi":
      $("p-cats").replaceChildren(...ev.kategoriler.map((c) => catRow(c.key, c.toplam)));
      if (ev.web) $("p-mode").textContent = t("mode_web_short");
      break;
    case "kategori_basladi":
      log(`— ${CAT_TITLES[ev.key]} —`);
      break;
    case "post_basladi":
      stopWait();
      $("p-current").textContent = `${ev.post_id}${ev.baslik ? '  "' + ev.baslik + '"' : ""}  (${ev.sira}/${ev.toplam})`;
      setBytes(0, null);
      break;
    case "bayt":
      setBytes(ev.indirilen, ev.toplam);
      break;
    case "post_bitti": {
      const c = p.cats[ev.key];
      if (c) { c.done++; updateCat(ev.key, false); }
      p.counts[ev.durum] = (p.counts[ev.durum] || 0) + 1;
      renderCounts();
      if (ev.durum !== "atlandi") {
        S.doneTimes.push(Date.now());
        renderSpeed();
        const [key, cls] = STATUS_LOG[ev.durum] || [ev.durum, ""];
        const txt = key === "✔" ? key : t(key);
        const what = ev.dosyalar.length ? ev.dosyalar.join(", ") : ev.post_id;
        log(`${txt} ${what}${ev.not && ev.durum !== "silinmis" ? " — " + ev.not : ""}`, cls);
      }
      break;
    }
    case "kategori_bitti":
      updateCat(ev.key, true);
      break;
    case "mod_degisti":
      $("p-mode").textContent = t("mode_auto_web");
      log(ev.neden === "nsfw" ? t("log_switch_nsfw") : t("log_switch_ch"));
      break;
    case "dogrulama_gerekli":
      $("ch-count").textContent = t("ch_count", { n: ev.sayi });
      $("b-challenge").hidden = false;
      log(t("log_ch") + ev.url);
      break;
    case "dogrulama_cozuldu":
      $("b-challenge").hidden = true;
      log(t("log_ch_done"), "ok");
      break;
    case "giris_gerekli_ilk":
      $("b-login").hidden = false;
      break;
    case "duraklatildi":
      $("paused-text").textContent = ev.neden === "giris" ? t("paused_login") : t("paused_errors");
      $("b-paused").hidden = false;
      break;
    case "devam_ediyor":
      $("b-paused").hidden = true;
      break;
    case "bekliyor":
      $("b-challenge").hidden = true;
      startWait(ev.saniye, ev.neden);
      break;
    case "hata":
      log("✖ " + ev.mesaj, "bad");
      toast("✖ " + ev.mesaj, 6000);
      break;
    case "bitti":
      stopWait();
      renderSummary(ev);
      break;
  }
}

// ---------- summary ----------

async function renderSummary(ev) {
  $("sum-title").textContent = ev.iptal ? t("sum_stopped") : t("sum_done");
  $("sum-rows").replaceChildren(
    ...ev.ozet.map((o) => el("tr", {},
      el("td", { text: CAT_TITLES[o.key] }),
      ...[o.indirildi, o.silinmis, o.giris_gerekli, o.medya_yok, o.hata, o.atlandi].map((n) => el("td", { class: "num", text: String(n) })),
      el("td", {}, el("button", { class: "ghost", text: t("open_folder"), onclick: () => invoke("open_folder", { category: o.key }).catch((e) => toast(errText(e))) }))))
  );
  try { S.summary = await invoke("summary"); } catch (_) { /* ignore */ }
  const retry = S.summary ? S.summary.categories.filter((c) => c.retryable > 0) : [];
  const n = retry.reduce((a, c) => a + c.retryable, 0);
  const b = $("btn-retry");
  b.textContent = t("retry", { n });
  b.disabled = n === 0;
  b.onclick = () => startDownload(retry.map((c) => c.key), true);
  show("s-summary");
}

// ---------- wiring ----------

function wire() {
  for (const b of document.querySelectorAll(".help-btn")) b.onclick = showIntro;
  $("btn-pick").onclick = pickFile;
  $("btn-pick2").onclick = pickFile;
  $("btn-other").onclick = pickFile;
  $("btn-quit").onclick = () => invoke("quit");
  $("btn-ips").onclick = () => { $("ips").hidden = !$("ips").hidden; $("btn-ips").textContent = $("ips").hidden ? t("show") : t("hide"); };
  $("btn-anon").onclick = anonymizeFlow;
  $("btn-reset-profile").onclick = resetProfileFlow;
  $("btn-reset-profile2").onclick = resetProfileFlow;
  $("btn-download").onclick = renderSelect;
  $("btn-back").onclick = () => show("s-info");
  $("btn-all").onclick = () => {
    const boxes = [...document.querySelectorAll("#sel-cats input:not(:disabled)")].filter((i) => i.value !== "comments");
    const all = boxes.every((b) => b.checked);
    boxes.forEach((b) => (b.checked = !all));
  };
  $("btn-start").onclick = () => {
    const cats = selectedCats();
    if (!cats.length) return toast(t("pick_one"));
    startDownload(cats, false);
  };
  const login = () => invoke("open_login").catch((e) => toast(errText(e)));
  $("btn-login").onclick = login;
  $("btn-login2").onclick = () => { login(); log(t("log_login_req")); };

  $("sp-plus").onclick = () => changeSpeed(2);
  $("sp-minus").onclick = () => changeSpeed(0.5);
  invoke("speed").then((v) => { S.speed = v; renderSpeed(); }).catch(() => {});
  setInterval(() => { if (!$("s-progress").hidden) renderSpeed(); }, 5000);
  $("opt-monitor").onchange = (e) =>
    invoke("set_monitor", { index: Number(e.target.value) })
      .then(() => toast(t("monitor_saved")))
      .catch((err) => toast(errText(err)));
  $("btn-show").onclick = () => invoke("show_ninegag_window").catch((e) => toast(errText(e)));
  $("ch-front").onclick = () => invoke("show_ninegag_window").catch((e) => toast(errText(e)));
  $("ch-wait").onclick = () => invoke("control", { action: "retry_later", minutes: 10 }).catch((e) => toast(errText(e)));
  $("ch-now").onclick = () => invoke("control", { action: "resume" }).catch((e) => toast(errText(e)));
  $("wait-now").onclick = () => invoke("control", { action: "resume" }).catch((e) => toast(errText(e)));
  $("btn-resume").onclick = () => invoke("control", { action: "resume" }).catch((e) => toast(errText(e)));
  $("btn-cancel").onclick = () => {
    $("btn-cancel").disabled = true;
    log(t("stopping"));
    invoke("control", { action: "cancel" }).catch((e) => toast(errText(e)));
  };
  $("btn-home").onclick = async () => {
    try { renderInfo(await invoke("summary")); } catch (_) { show("s-info"); }
  };

  document.addEventListener("keydown", (e) => {
    if (!$("modal").hidden) return;
    if (e.key === "Enter" && !$("s-info").hidden) renderSelect();
    else if (e.key === "Escape" && !$("s-select").hidden) show("s-info");
    else if (e.ctrlKey && e.key.toLowerCase() === "o" && !$("s-missing").hidden) { e.preventDefault(); pickFile(); }
  });

  // Drag & drop (Tauri window event).
  listen("tauri://drag-enter", () => $("dropzone").classList.add("over"));
  listen("tauri://drag-leave", () => $("dropzone").classList.remove("over"));
  listen("tauri://drag-drop", (e) => {
    $("dropzone").classList.remove("over");
    const paths = (e.payload && e.payload.paths) || [];
    const html = paths.find((p) => /\.html?$/i.test(p));
    if (!html) return toast(t("drop_html"));
    if (!$("s-progress").hidden) return toast(t("busy_switch"));
    loadPath(html);
  });

  listen("indirme", (e) => onEvent(e.payload));
  listen("giris", (e) => { S.login = e.payload; renderLogin(); });
}

init();
