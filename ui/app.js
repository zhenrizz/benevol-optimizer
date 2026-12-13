/* Benevol Optimizer: interface. Fala com o backend em Rust via invoke(). */
"use strict";

const T = window.__TAURI__;
const invoke = (cmd, args) => T.core.invoke(cmd, args);
const win = T.window.getCurrentWindow();

const $ = (s, el = document) => el.querySelector(s);
const $$ = (s, el = document) => [...el.querySelectorAll(s)];
const h = (tag, attrs = {}, ...kids) => {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (k === "class") el.className = v;
    else if (k === "html") el.innerHTML = v;
    else if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
    else if (v !== false && v != null) el.setAttribute(k, v === true ? "" : v);
  }
  for (const kid of kids.flat()) if (kid != null && kid !== false) el.append(kid.nodeType ? kid : document.createTextNode(kid));
  return el;
};

const GB = 1024 ** 3;
const fmtBytes = (b) => b >= GB ? `${(b / GB).toFixed(b >= 10 * GB ? 0 : 1).replace(".", ",")} GB` : b >= 1048576 ? `${Math.round(b / 1048576)} MB` : b > 0 ? `${Math.max(1, Math.round(b / 1024))} KB` : "0 MB";
const fmtMs = (ms) => `${ms.toFixed(ms < 1 ? 2 : 1).replace(".", ",")} ms`;
const fmtUptime = (s) => { const d = Math.floor(s / 86400), hh = Math.floor(s % 86400 / 3600), m = Math.floor(s % 3600 / 60); return d ? `${d} d ${hh} h` : hh ? `${hh} h ${m} min` : `${m} min`; };
const fmtAgo = (t) => {
  const s = Date.now() / 1000 - t;
  if (s < 60) return "agora";
  if (s < 3600) return `há ${Math.floor(s / 60)} min`;
  if (s < 86400) return `há ${Math.floor(s / 3600)} h`;
  return new Date(t * 1000).toLocaleDateString("pt-BR", { day: "numeric", month: "short" });
};
const errText = (e) => typeof e === "string" ? e : e?.message || String(e);
const plural = (n, one, many) => `${n} ${n === 1 ? one : many}`;

const ICON = {
  cpu: '<svg viewBox="0 0 24 24"><rect x="6" y="6" width="12" height="12" rx="2"/><rect x="9.5" y="9.5" width="5" height="5"/><path d="M9 3v3M15 3v3M9 18v3M15 18v3M3 9h3M3 15h3M18 9h3M18 15h3"/></svg>',
  gpu: '<svg viewBox="0 0 24 24"><rect x="3" y="7" width="18" height="10" rx="2"/><circle cx="9" cy="12" r="2.5"/><circle cx="16" cy="12" r="2.5"/><path d="M6 17v3"/></svg>',
  ram: '<svg viewBox="0 0 24 24"><rect x="3" y="7" width="18" height="9" rx="1.5"/><path d="M7 16v3M11 16v3M15 16v3M7 10v3M11 10v3M15 10v3M19 10v3"/></svg>',
  disk: '<svg viewBox="0 0 24 24"><rect x="4" y="5" width="16" height="14" rx="2.5"/><circle cx="15.5" cy="12" r="2"/><path d="M7.5 15.5h2"/></svg>',
  clock: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8.5"/><path d="M12 7.5V12l3 2"/></svg>',
  board: '<svg viewBox="0 0 24 24"><rect x="3.5" y="3.5" width="17" height="17" rx="2"/><path d="M8 8h4v4H8zM15 8h2M15 11h2M8 15.5h9"/></svg>',
  net: '<svg viewBox="0 0 24 24"><path d="M2.5 9a14 14 0 0 1 19 0M5.5 12.5a9.5 9.5 0 0 1 13 0M8.5 16a5 5 0 0 1 7 0"/><circle cx="12" cy="19" r="1"/></svg>',
  check: '<svg viewBox="0 0 24 24"><path d="m5 12.5 4.5 4.5L19 7.5"/></svg>',
  pc: '<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4"/></svg>',
  router: '<svg viewBox="0 0 24 24"><rect x="3" y="13" width="18" height="6" rx="2"/><path d="M7 16h.01M11 16h.01M8 9a6 6 0 0 1 8 0M10.5 11.5a2.5 2.5 0 0 1 3 0"/></svg>',
  globe: '<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8.5"/><path d="M3.5 12h17M12 3.5c2.5 2.5 3.5 5.5 3.5 8.5s-1 6-3.5 8.5c-2.5-2.5-3.5-5.5-3.5-8.5s1-6 3.5-8.5Z"/></svg>',
  dns: '<svg viewBox="0 0 24 24"><rect x="4" y="4" width="16" height="6" rx="1.5"/><rect x="4" y="14" width="16" height="6" rx="1.5"/><path d="M8 7h.01M8 17h.01"/></svg>',
  undo: '<svg viewBox="0 0 24 24"><path d="M4 9h11a5 5 0 0 1 0 10H9"/><path d="m8 5-4 4 4 4"/></svg>',
};
const KIND_ICON = { ajuste: "cpu", memoria: "ram", limpeza: "disk", rede: "net", jogo: "gpu", energia: "clock", sistema: "board" };

/* ----------------------------------------------------------- aviso e diálogo */
let toastTimer;
function toast(msg, kind = "good") {
  const t = $("#toast");
  t.textContent = msg;
  t.className = `show ${kind}`;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => (t.className = ""), kind === "bad" ? 6000 : 3200);
}

function ask(title, text, yes = "Continuar") {
  return new Promise((resolve) => {
    const sheet = $("#sheet");
    $("#sheet-title").textContent = title;
    $("#sheet-text").textContent = text;
    $("#sheet-yes").textContent = yes;
    sheet.hidden = false;
    $("#sheet-yes").focus();
    const done = (v) => { sheet.hidden = true; $("#sheet-yes").onclick = $("#sheet-no").onclick = sheet.onclick = null; document.removeEventListener("keydown", esc); resolve(v); };
    const esc = (e) => { if (e.key === "Escape") done(false); };
    document.addEventListener("keydown", esc);
    $("#sheet-yes").onclick = () => done(true);
    $("#sheet-no").onclick = () => done(false);
    sheet.onclick = (e) => { if (e.target === sheet) done(false); };
  });
}

async function busy(btn, fn) {
  btn.classList.add("busy");
  try { return await fn(); } finally { btn.classList.remove("busy"); }
}

function toggle(on, label, onclick, disabled = false) {
  const sw = h("button", { class: "toggle", role: "switch", "aria-checked": on === "mixed" ? "mixed" : String(!!on), "aria-label": label, disabled }, h("i"));
  if (onclick) sw.addEventListener("click", async () => {
    sw.classList.add("busy");
    try { await onclick(sw.getAttribute("aria-checked") !== "true", sw); } catch (e) { toast(errText(e), "bad"); }
    sw.classList.remove("busy");
  });
  return sw;
}

/* Linha suave com área, em SVG, para os gráficos ao vivo. */
function spark(values, max = 100, cls = "") {
  const W = 200, H = 48, n = Math.max(values.length, 2);
  const pts = values.map((v, i) => [i * W / (n - 1), H - 3 - Math.min(1, v / max) * (H - 6)]);
  const line = pts.map((p, i) => `${i ? "L" : "M"}${p[0].toFixed(1)} ${p[1].toFixed(1)}`).join("");
  const area = pts.length ? `${line}L${pts.at(-1)[0].toFixed(1)} ${H}L0 ${H}Z` : "";
  return `<svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" class="spark ${cls}"><path d="${area}" class="a"/><path d="${line}" class="l"/></svg>`;
}

/* ----------------------------------------------------------- navegação */
const loaded = new Set();
let tab = "home";
const LOADERS = { tweaks: () => loadTweaks(), games: () => loadGames(), memory: () => loadMemory(), network: () => loadNetwork(), clean: () => loadClean(), tools: () => loadTools(), apps: () => loadApps() };
function go(name) {
  tab = name;
  $$(".rail-btn[data-tab]").forEach((b) => b.classList.toggle("active", b.dataset.tab === name));
  $$("#main > .view").forEach((v) => (v.hidden = v.id !== `view-${name}`));
  const v = $(`#view-${name}`);
  v.style.animation = "none"; void v.offsetWidth; v.style.animation = "";
  $("#main").scrollTop = 0;
  if (name === "home") loadHome();
  if (name === "tools" && loaded.has("tools")) loadHistory();
  if (name === "memory") pollMemTop();
  if (!loaded.has(name)) { loaded.add(name); LOADERS[name]?.(); }
  else if (name === "tweaks") renderTweaks();
}

$$(".rail-btn[data-tab]").forEach((b) => b.addEventListener("click", () => go(b.dataset.tab)));
$$("[data-go]").forEach((b) => b.addEventListener("click", () => go(b.dataset.go)));
$('[data-action="minimize"]').addEventListener("click", () => win.minimize());
$('[data-action="close"]').addEventListener("click", async () => {
  const toTray = await invoke("app_close");
  if (toTray) toast("Continua na bandeja: timer, Modo Jogo e limpezas automáticas seguem ativos.");
});
$("#main").addEventListener("scroll", (e) => document.body.classList.toggle("scrolled", e.target.scrollTop > 8), { passive: true });
document.addEventListener("visibilitychange", () => document.body.classList.toggle("paused", document.hidden));
document.addEventListener("keydown", (e) => {
  if (e.key === "/" && document.activeElement?.tagName !== "INPUT") { e.preventDefault(); $("#search").focus(); }
});

/* ----------------------------------------------------------- topo */
function tickClock() {
  const d = new Date();
  $("#clock").textContent = d.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
  $("#date").textContent = d.toLocaleDateString("pt-BR", { weekday: "long", day: "numeric", month: "long" });
}
tickClock();
setInterval(tickClock, 15000);

/* ----------------------------------------------------------- estado compartilhado */
let info = null;
let tweaks = [];
let live = null;
const series = { cpu: [], ram: [], ping: [] };
const push = (k, v, n = 60) => { series[k].push(v); if (series[k].length > n) series[k].shift(); };

const shortCpu = (s) => s.replace(/\((R|TM)\)/gi, "").replace(/^(AMD|Intel)\s+/i, "").replace(/\s+\d+-Core Processor/i, "").replace(/\s+CPU.*$/i, "").replace(/\s+with Radeon.*$/i, "").trim();
const shortGpu = (s) => s.replace(/^NVIDIA\s+(GeForce\s+)?/i, "").replace(/^AMD\s+Radeon\s*/i, "Radeon ").replace(/\(TM\)/g, "").trim();

async function refreshTweaks() {
  tweaks = await invoke("tweaks_list");
  updateScore();
  return tweaks;
}

const usable = (t) => t.state !== "na";
const inLevel = (t, lv) => usable(t) && !t.adv && (lv === "padrao" ? t.rec : t.rec || t.max);

function updateScore() {
  const rec = tweaks.filter((t) => inLevel(t, "padrao"));
  const on = rec.filter((t) => t.state === "on").length;
  $("#score-n").textContent = on;
  $("#score-of").textContent = `de ${rec.length}`;
  $("#score-fill").style.strokeDashoffset = 326.7 * (1 - (rec.length ? on / rec.length : 0));
  const left = rec.length - on;
  $("#btn-optimize").lastChild.textContent = left ? `Otimizar (${left})` : "Padrão completo";
}

/* ----------------------------------------------------------- painel */
async function loadHome() {
  try {
    if (!info) {
      info = await invoke("sys_info");
      const a = $("#admin-chip");
      a.textContent = info.admin ? "Administrador" : "Sem administrador";
      a.className = `chip ${info.admin ? "ok" : "bad"}`;
      a.title = info.admin ? "" : "Ajustes do sistema (HKLM), RAM e energia precisam do app aberto como administrador.";
    }
    const gpu = info.gpus[0]?.name || "";
    $("#hero-title").textContent = gpu ? `${shortCpu(info.cpu)} + ${shortGpu(gpu)}` : shortCpu(info.cpu);
    $("#hero-sub").textContent = `${info.os} · ${info.build} · ${Math.round(info.ram_total / GB)} GB de RAM`;
    pollLive();
    loadHistory();
    refreshGameChip();
    await refreshTweaks();
  } catch (e) {
    toast(errText(e), "bad");
  }
}

function renderTiles() {
  if (!live) return;
  const cpu = series.cpu.at(-1) ?? 0, ping = series.ping.at(-1);
  const tile = (k, v, s, data, max, cls) => h("div", { class: "tile" },
    h("span", { class: "k" }, k), h("span", { class: "v mono" }, v), h("span", { class: "s" }, s), h("div", { class: "spk", html: spark(data, max, cls) }));
  const pmax = Math.max(60, ...series.ping.filter((x) => x != null));
  $("#tiles").replaceChildren(
    tile("CPU", `${Math.round(cpu)}%`, `${info?.threads ?? ""} threads`, series.cpu, 100, cpu > 85 ? "hot" : ""),
    tile("Memória", `${live.ram_load}%`, `${fmtBytes(live.ram_total - live.ram_avail)} de ${fmtBytes(live.ram_total)}`, series.ram, 100, live.ram_load > 85 ? "hot" : ""),
    tile("Ping", ping == null ? "—" : `${ping} ms`, "até 1.1.1.1", series.ping.map((x) => x ?? 0), pmax, ping > 80 ? "hot" : ""),
    tile("Timer", fmtMs(live.timer_ms), live.timer_ms <= 0.6 ? "Resolução máxima" : "Padrão do Windows", [], 1, ""),
  );
}

function hwCards() {
  const c = $("#hw-cards");
  const l = live;
  const card = (icon, k, v, s, extra) => h("div", { class: "card" }, h("span", { class: "k", html: `${ICON[icon]}${k}` }), h("span", { class: "v" }, v), s ? h("span", { class: "s" }, s) : null, extra || null);
  const bar = (parts) => h("div", { class: "bar" }, parts.map(([w, cls]) => h("i", { class: cls || "", style: `width:${Math.max(0, Math.min(100, w))}%` })));
  const gpus = info.gpus;
  c.replaceChildren(
    card("cpu", "Processador", shortCpu(info.cpu), `${info.threads} threads`),
    card("gpu", "Placa de vídeo", shortGpu(gpus[0]?.name || "Não encontrada"), [gpus[0] && `Driver ${gpus[0].driver}`, ...gpus.slice(1).map((g) => `+ ${shortGpu(g.name)}`)].filter(Boolean).join(" · ")),
    ...info.disks.map((d) => card("disk", `Disco ${d.letter}`, `${fmtBytes(d.free)} livres`, `de ${fmtBytes(d.total)}`, bar([[(1 - d.free / d.total) * 100, d.free / d.total < .08 ? "" : "green"]]))),
    card("board", "Ligado há", fmtUptime(l.uptime_s), info.board || ""),
  );
}

let pingTick = 0;
async function pollLive() {
  try {
    const [l, cpu] = await Promise.all([invoke("sys_live"), invoke("cpu_now")]);
    live = l;
    push("cpu", cpu);
    push("ram", l.ram_load);
  } catch { return; }
  if (pingTick++ % 2 === 0) invoke("ping_now").then((p) => { push("ping", p, 30); if (tab === "home") renderTiles(); }).catch(() => {});
  $("#timer-chip").textContent = `Timer ${fmtMs(live.timer_ms)}`;
  $("#timer-chip").className = `chip mono ${live.timer_ms <= 0.6 ? "ok" : ""}`;
  if (tab === "home" && info) { renderTiles(); hwCards(); }
  if (tab === "memory") renderMem();
}
setInterval(() => { if (!document.hidden) pollLive(); }, 2000);

function histRows(list) {
  if (!list.length) return [h("p", { class: "empty" }, "Nada por aqui ainda. O que o Benevol fizer aparece nesta lista.")];
  return list.map((e) => h("div", { class: `ev ${e.kind}` },
    h("span", { class: "ico", html: ICON[KIND_ICON[e.kind]] || ICON.check }),
    h("span", { class: "t" }, e.text), e.bytes ? h("span", { class: "b mono" }, `+${fmtBytes(e.bytes)}`) : h("span"),
    h("span", { class: "w" }, fmtAgo(e.t))));
}
async function loadHistory() {
  try {
    const list = await invoke("history");
    $("#home-hist").replaceChildren(...histRows(list.slice(0, 6)));
    $("#hist-full").replaceChildren(...histRows(list.slice(0, 120)));
    const week = list.filter((e) => Date.now() / 1000 - e.t < 7 * 86400);
    const freed = week.reduce((a, e) => a + e.bytes, 0);
    $("#hist-count").textContent = `${plural(week.length, "ação", "ações")} nesta semana${freed ? ` · ${fmtBytes(freed)} liberados` : ""}`;
  } catch {}
}

$("#btn-optimize").addEventListener("click", () => applyLevel("padrao", $("#btn-optimize")));
const restore = (e) => busy(e.currentTarget, async () => {
  try { toast(await invoke("restore_point")); } catch (x) { toast(errText(x), "bad"); }
});
$("#btn-restore").addEventListener("click", restore);
$("#btn-restore2").addEventListener("click", restore);

$$(".qa").forEach((b) => b.addEventListener("click", () => busy(b, async () => {
  try {
    if (b.dataset.qa === "ram") { const f = await invoke("ram_purge", { trim: false }); toast(`${fmtBytes(f)} liberados.`); }
    if (b.dataset.qa === "clean") { const f = await invoke("clean_run", { ids: ["temp", "dumps", "dns"] }); toast(`${fmtBytes(f)} liberados e cache de DNS limpo.`); }
    if (b.dataset.qa === "game") { const st = await invoke("gamemode_get"); renderGameMode(await invoke("gamemode_set", { config: { ...st.config, enabled: !st.config.enabled } })); toast(st.config.enabled ? "Modo Jogo automático desligado." : "Modo Jogo automático ligado: ele entra sozinho quando um jogo abrir."); }
    if (b.dataset.qa === "net") { go("network"); return; }
    loadHistory();
  } catch (x) { toast(errText(x), "bad"); }
})));

/* ----------------------------------------------------------- ajustes */
const CATS = [["all", "Todos"], ["cpu", "Kernel e CPU"], ["gpu", "Placa de vídeo"], ["entrada", "Mouse e teclado"], ["visual", "Visual"], ["rede", "Rede"],
  ["armazenamento", "Armazenamento"], ["sistema", "Sistema e serviços"], ["privacidade", "Privacidade"], ["experiencia", "Experiência"]];
const LEVELS = [
  ["padrao", "Padrão", "Recomendado", "Os ajustes seguros que quase todo PC quer: prioridade de jogos, mouse sem aceleração, rede sem limite e menos telemetria."],
  ["maximo", "Máximo", "", "Tudo do Padrão mais efeitos visuais, serviços que sobram, privacidade completa e limpeza do Windows. O que não serve para este PC é pulado."],
  ["custom", "Personalizado", "", "Escolha ajuste por ajuste na lista abaixo. Extras avançados só ligam por aqui."],
];
let cat = "all";
let stateFilter = "all";

async function loadTweaks() {
  try { await refreshTweaks(); } catch (e) { toast(errText(e), "bad"); }
  renderTweaks();
}

function renderLevels() {
  $("#levels").replaceChildren(...LEVELS.map(([id, name, badge, desc]) => {
    const set = id === "custom" ? tweaks.filter((t) => usable(t) && t.cat !== "apps") : tweaks.filter((t) => inLevel(t, id));
    const on = set.filter((t) => t.state === "on").length;
    const full = id !== "custom" && on === set.length;
    const btn = id === "custom"
      ? h("button", { class: "btn", onclick: () => $("#tw-filters").scrollIntoView({ behavior: "smooth", block: "start" }) }, "Escolher abaixo")
      : h("button", { class: `btn ${full ? "" : "primary"}`, disabled: full }, full ? "Aplicado" : `Aplicar (${set.length - on})`);
    if (id !== "custom" && !full) btn.addEventListener("click", () => applyLevel(id, btn));
    return h("div", { class: `level ${full ? "done" : ""}` },
      h("div", { class: "lv-head" }, h("h3", {}, name), badge && h("span", { class: "chip small dot" }, badge)),
      h("span", { class: "lv-n mono" }, `${on} de ${set.length} ligados`),
      h("div", { class: "bar" }, h("i", { class: "green", style: `width:${set.length ? on / set.length * 100 : 0}%` })),
      h("p", {}, desc), btn);
  }));
}

async function applyLevel(id, btn) {
  if (!tweaks.length) await refreshTweaks();
  const todo = tweaks.filter((t) => inLevel(t, id) && t.state !== "on");
  const name = id === "padrao" ? "Padrão" : "Máximo";
  const ok = await ask(`Aplicar o nível ${name}`,
    `Vai ligar ${plural(todo.length, "ajuste", "ajustes")}${id === "padrao" ? ", criar e ativar o plano Benevol Performance e fixar o timer em 0,5 ms" : ""}.\n\nCada um continua desligável na lista, e desligar volta ao valor anterior. Se quiser, crie antes um ponto de restauração.`, "Aplicar");
  if (!ok) return;
  await busy(btn, async () => {
    const errs = await invoke("tweaks_batch", { ids: todo.map((t) => t.id), on: true, label: `Nível ${name} aplicado` });
    let extraErr = null;
    if (id === "padrao") {
      try { await invoke("power_create"); } catch (x) { extraErr = errText(x); }
      await invoke("timer_set", { value: 5000 });
    }
    await refreshTweaks();
    pollLive(); loadHistory();
    const nErr = Object.keys(errs).length;
    const reboot = todo.some((t) => t.reboot && !errs[t.id]);
    if (nErr || extraErr) toast(`${todo.length - nErr} aplicados, ${nErr} com erro. ${Object.values(errs)[0] || extraErr}`, "bad");
    else toast(`Pronto: ${plural(todo.length, "ajuste aplicado", "ajustes aplicados")}.${reboot ? " Reinicie o PC para alguns valerem." : ""}`);
    if (loaded.has("tweaks")) renderTweaks();
    if (loaded.has("tools")) loadTools();
  });
}

function renderTweaks() {
  renderLevels();
  const q = $("#search").value.trim().toLowerCase();
  const pool = tweaks.filter((t) => t.cat !== "apps");
  const match = (t) => (!q || `${t.title} ${t.desc}`.toLowerCase().includes(q))
    && (stateFilter === "all" || (stateFilter === "on" ? t.state === "on" : t.state !== "on"));
  $("#tw-filters").replaceChildren(...CATS.map(([id, label]) => {
    const list = pool.filter((t) => id === "all" || t.cat === id);
    const on = list.filter((t) => t.state === "on").length;
    return h("button", { class: `pill ${cat === id ? "active" : ""}`, onclick: () => { cat = id; renderTweaks(); } }, label, h("span", { class: "n" }, `${on}/${list.length}`));
  }));
  const list = pool.filter((t) => (cat === "all" || t.cat === cat) && match(t));
  $("#tw-count").textContent = `${pool.filter((t) => t.state === "on").length} de ${pool.length} ligados`;
  $("#tw-empty").hidden = list.length > 0;
  const main = list.filter((t) => !t.adv && usable(t));
  const adv = list.filter((t) => t.adv && usable(t));
  const na = list.filter((t) => !usable(t));
  let i = 0;
  const out = main.map((t) => tweakRow(t, i++));
  if (cat !== "all" && main.some((t) => t.backup)) out.unshift(h("div", { class: "cat-tools" },
    h("button", { class: "link", html: `${ICON.undo}Desfazer categoria`, onclick: () => undoSet(main.filter((t) => t.backup), "esta categoria") })));
  if (adv.length) out.push(h("div", { class: "group-head warn" }, h("b", {}, "Extras avançados"), h("span", {}, "Têm efeito colateral. Não entram nos níveis Padrão e Máximo: ligue só se souber o que está trocando.")), ...adv.map((t) => tweakRow(t, i++)));
  if (na.length) out.push(h("div", { class: "group-head" }, h("b", {}, "Não se aplicam a este PC"), h("span", {}, "E o motivo de cada um.")), ...na.map((t) => tweakRow(t, i++)));
  $("#tw-list").replaceChildren(...out);
}

function tweakRow(t, i) {
  const chips = [
    t.state !== "na" && t.rec && h("span", { class: "chip small dot" }, "Padrão"),
    t.state !== "na" && !t.rec && t.max && h("span", { class: "chip small" }, "Máximo"),
    t.risk === "moderado" && h("span", { class: "chip small warn" }, "Moderado"),
    t.risk === "arriscado" && h("span", { class: "chip small bad" }, "Arriscado"),
    t.reboot && t.state !== "na" && h("span", { class: "chip small" }, "Pede reinício"),
    t.state === "partial" && h("span", { class: "chip small warn" }, "Parcial"),
  ];
  const sw = toggle(t.state === "on" ? true : t.state === "partial" ? "mixed" : false, t.title, async (next) => {
    if (next && t.risk === "arriscado" && !(await ask(t.title, `${t.desc}\n\nPode ser desfeito aqui mesmo depois.`, "Ligar mesmo assim"))) return;
    const v = await invoke("tweak_set", { id: t.id, on: t.state !== "on" });
    Object.assign(t, v);
    updateScore();
    if (v.state === "on" && t.reboot) toast("Aplicado. Vale depois de reiniciar o PC.");
    renderTweaks();
  }, t.state === "na");
  return h("div", { class: `row ${t.state === "on" ? "on" : ""} ${t.state === "na" ? "na" : ""}`, style: `animation-delay:${Math.min(i, 12) * 22}ms` },
    h("div", {}, h("h3", {}, t.title, ...chips), h("p", {}, t.state === "na" && t.why ? t.why : t.desc)), sw);
}

async function undoSet(list, what) {
  if (!list.length) return toast("Nada para desfazer aqui.");
  if (!(await ask("Desfazer", `Volta ${plural(list.length, "ajuste", "ajustes")} de ${what} para os valores que estavam antes do Benevol.`, "Desfazer"))) return;
  const errs = await invoke("tweaks_batch", { ids: list.map((t) => t.id), on: false });
  await refreshTweaks(); renderTweaks(); loadHistory();
  const n = Object.keys(errs).length;
  n ? toast(`${n} não puderam ser desfeitos. ${Object.values(errs)[0]}`, "bad") : toast("Voltou ao que era antes.");
}

$("#search").addEventListener("input", () => {
  if (tab !== "tweaks") { cat = "all"; go("tweaks"); }
  renderTweaks();
});
$$("#tw-state button").forEach((b) => b.addEventListener("click", () => {
  stateFilter = b.dataset.s;
  $$("#tw-state button").forEach((x) => x.classList.toggle("on", x === b));
  renderTweaks();
}));
$("#btn-undo-all").addEventListener("click", (e) => busy(e.currentTarget, () => undoSet(tweaks.filter((t) => t.backup), "tudo o que o Benevol aplicou")));

/* ----------------------------------------------------------- modo jogo */
const GM_OPTS = [
  ["priority", "Prioridade alta para o jogo", "O Windows dá CPU ao jogo antes dos outros programas."],
  ["plan", "Plano Benevol Performance", "Troca o plano de energia durante a partida e volta ao anterior no fim."],
  ["timer", "Timer de 0,5 ms", "Só durante a partida, se o timer fixo estiver desligado em Ferramentas."],
  ["purge", "Liberar RAM em espera ao abrir", "Começa a partida com o máximo de memória livre."],
  ["trim", "Reduzir a memória dos outros programas", "Navegador e apps abertos devolvem RAM. Eles podem demorar um pouco ao voltar."],
  ["lower_bg", "Launchers em prioridade baixa", "Steam, Epic, Battle.net, OneDrive e afins ficam atrás do jogo enquanto você joga."],
];
let gm = null;

async function loadGames() {
  try {
    renderGameMode(await invoke("gamemode_get"));
    renderGames(await invoke("games_list"));
  } catch (e) { toast(errText(e), "bad"); }
}

function renderGameMode(st) {
  gm = st;
  $("#gm-enabled").setAttribute("aria-checked", String(st.config.enabled));
  $("#gm-opts").classList.toggle("off", !st.config.enabled);
  $("#gm-opts").replaceChildren(...GM_OPTS.map(([k, title, desc]) => h("div", { class: "opt-row" },
    h("div", {}, h("b", {}, title), h("small", {}, desc)),
    toggle(st.config[k], title, async (next) => renderGameMode(await invoke("gamemode_set", { config: { ...gm.config, [k]: next } }))))));
  const s = st.playing || st.last;
  $("#gm-status").replaceChildren(s ? h("div", { class: `session ${st.playing ? "live" : ""}` },
    h("span", { class: "k" }, st.playing ? "Jogando agora" : "Última partida"),
    h("b", {}, s.game), h("span", { class: "muted" }, `${fmtUptime(s.secs)}${s.freed ? ` · ${fmtBytes(s.freed)} liberados` : ""}`),
    h("div", { class: "acts" }, s.actions.map((a) => h("span", { class: "chip small ok" }, a)))) :
    h("p", { class: "muted" }, st.config.enabled ? "Esperando um jogo da lista abrir." : "Desligado."));
  const qa = $("#qa-game-s");
  if (qa) qa.textContent = st.playing ? `Ativo: ${st.playing.game}` : st.config.enabled ? "Ligado: entra sozinho" : "Desligado";
  refreshGameChip(st);
}
$("#gm-enabled").addEventListener("click", async (e) => {
  const next = e.currentTarget.getAttribute("aria-checked") !== "true";
  try { renderGameMode(await invoke("gamemode_set", { config: { ...gm.config, enabled: next } })); } catch (x) { toast(errText(x), "bad"); }
});

async function refreshGameChip(st) {
  try { st = st || await invoke("gamemode_get"); } catch { return; }
  const c = $("#game-chip");
  c.hidden = !st.playing;
  if (st.playing) c.textContent = `Modo Jogo: ${st.playing.game}`;
  const qa = $("#qa-game-s");
  if (qa && !st.playing) qa.textContent = st.config.enabled ? "Ligado: entra sozinho" : "Desligado";
}
setInterval(() => { if (!document.hidden) { refreshGameChip(); if (tab === "games") invoke("gamemode_get").then(renderGameMode).catch(() => {}); } }, 5000);

function renderGames(list) {
  $("#gm-count").textContent = plural(list.length, "jogo na lista", "jogos na lista");
  $("#gm-grid").replaceChildren(...list.map((g, i) => {
    const opt = (label, what, on) => h("div", { class: "opt" }, h("span", {}, label),
      toggle(on, `${label}: ${g.title}`, async (next, sw) => { await invoke("game_set", { exe: g.exe, what, on: next }); sw.setAttribute("aria-checked", String(next)); }));
    const art = h("div", { class: "art", style: g.cover ? `background-image:url("${g.cover}")` : "" }, g.cover ? null : h("span", { class: "gen" }, g.title.slice(0, 1)));
    const body = h("div", { class: "body" }, h("h3", { title: g.exe }, g.title),
      g.supported
        ? [opt("CPU em prioridade alta", "cpu", g.cpu_high), opt("Sempre na GPU dedicada", "gpu", g.gpu_high), opt("Tela cheia exclusiva", "fso", g.fso_off)]
        : h("span", { class: "note" }, "É um atalho (.lnk). Adicione o .exe do jogo para ajustar e para o Modo Jogo reconhecer."),
      !g.from_launcher && h("button", { class: "rm", onclick: async () => renderGames(await invoke("game_remove", { exe: g.exe })) }, "Remover da lista"));
    return h("div", { class: "game", style: `animation-delay:${i * 40}ms` }, art, body);
  }));
}

$("#gm-add").addEventListener("submit", async (e) => {
  e.preventDefault();
  try { renderGames(await invoke("game_add", { exe: $("#gm-path").value })); $("#gm-path").value = ""; toast("Jogo adicionado."); }
  catch (x) { toast(errText(x), "bad"); }
});

/* ----------------------------------------------------------- memória */
let settings = null;

async function loadMemory() {
  try {
    settings = await invoke("settings_get");
    $("#auto-purge").setAttribute("aria-checked", String(settings.auto_purge));
    $("#purge-mb").value = String(settings.purge_below_mb);
  } catch (e) { toast(errText(e), "bad"); }
  renderMem();
}

function renderMem() {
  if (!live) return;
  const used = live.ram_total - live.ram_avail;
  $("#mem-pct").textContent = live.ram_load;
  $("#mem-fill").style.strokeDashoffset = 326.7 * (1 - live.ram_load / 100);
  $("#mem-fill").classList.toggle("hot", live.ram_load > 85);
  $("#mem-count").textContent = `${fmtBytes(used)} de ${fmtBytes(live.ram_total)}`;
  const kv = [["Em uso", fmtBytes(used)], ["Disponível", fmtBytes(live.ram_avail)], ["Em espera (cache)", live.standby != null ? fmtBytes(live.standby) : "—"], ["Total", fmtBytes(live.ram_total)]];
  $("#mem-kv").replaceChildren(...kv.flatMap(([k, v]) => [h("dt", {}, k), h("dd", { class: "mono" }, v)]));
  $("#mem-chart").innerHTML = spark(series.ram, 100, live.ram_load > 85 ? "hot" : "");
}

let memTopTimer = null;
async function pollMemTop() {
  clearTimeout(memTopTimer);
  if (tab !== "memory" || document.hidden) return;
  try {
    const list = await invoke("ram_top");
    const max = list[0]?.bytes || 1;
    $("#mem-top").replaceChildren(...list.map((p) => h("div", { class: "proc" },
      h("span", { class: "n" }, p.name, p.count > 1 ? h("small", {}, ` ×${p.count}`) : null),
      h("div", { class: "bar" }, h("i", { class: "green", style: `width:${p.bytes / max * 100}%` })),
      h("span", { class: "b mono" }, fmtBytes(p.bytes)))));
  } catch {}
  memTopTimer = setTimeout(pollMemTop, 3000);
}

async function purge(trim, btn) {
  await busy(btn, async () => {
    try { const freed = await invoke("ram_purge", { trim }); toast(`${fmtBytes(freed)} liberados.`); pollLive(); pollMemTop(); }
    catch (x) { toast(errText(x), "bad"); }
  });
}
$("#btn-purge").addEventListener("click", (e) => purge(false, e.currentTarget));
$("#btn-trim").addEventListener("click", (e) => purge(true, e.currentTarget));

async function saveAutoPurge(on) {
  settings = await invoke("auto_purge_set", { on, belowMb: Number($("#purge-mb").value) });
  $("#auto-purge").setAttribute("aria-checked", String(settings.auto_purge));
}
$("#auto-purge").addEventListener("click", () => saveAutoPurge($("#auto-purge").getAttribute("aria-checked") !== "true"));
$("#purge-mb").addEventListener("change", () => saveAutoPurge(settings?.auto_purge ?? false));

/* ----------------------------------------------------------- rede */
async function loadNetwork() {
  measureRoute();
  try { $("#btn-dns-prior").hidden = !(await invoke("dns_has_prior")); } catch {}
  if (!dnsList.length) $("#dns-list").replaceChildren(h("p", { class: "muted" }, "Clique em \"Testar velocidade\" para medir 8 servidores públicos e o que você usa hoje."));
}

function renderRoute(r) {
  const c = r.conn;
  const ms = (v) => v == null ? h("span", { class: "ms bad" }, "sem resposta") : h("span", { class: `ms ${v > 60 ? "warn" : ""}` }, `${v} ms`);
  const node = (icon, k, v, s, m) => h("div", { class: "node" }, h("span", { class: "ico", html: ICON[icon] }), h("span", { class: "k" }, k), h("b", {}, v), h("small", {}, s), m || null);
  const link = () => h("span", { class: "link-line" });
  if (!c) return $("#route").replaceChildren(h("p", { class: "muted" }, "Nenhuma conexão com internet encontrada."));
  $("#route").replaceChildren(
    node("pc", "Este PC", c.ip, c.alias), link(),
    node("net", "Placa", c.desc.replace(/\(R\)|\(TM\)/g, ""), c.speed || ""), link(),
    node("router", "Roteador", c.gw, "Gateway", ms(r.gw_ms)), link(),
    node("dns", "DNS", c.dns[0] || "—", c.manual ? "Definido à mão" : "Automático", ms(r.dns_ms)), link(),
    node("globe", "Internet", "1.1.1.1", "Cloudflare", ms(r.net_ms)));
}
async function measureRoute() {
  $("#route").classList.add("loading");
  try { renderRoute(await invoke("net_route")); } catch (e) { toast(errText(e), "bad"); }
  $("#route").classList.remove("loading");
}
$("#btn-route").addEventListener("click", measureRoute);
$("#btn-flush").addEventListener("click", (e) => busy(e.currentTarget, async () => {
  try { await invoke("net_flush"); toast("Cache de DNS e ARP limpos."); } catch (x) { toast(errText(x), "bad"); }
}));

let dnsList = [];
function renderDns() {
  const max = Math.max(...dnsList.map((d) => d.ms ?? 0), 1);
  $("#dns-list").replaceChildren(...dnsList.map((d, i) => {
    const btn = d.current ? h("span", { class: "chip small ok" }, "Em uso")
      : d.id === "atual" ? h("span") : h("button", { class: "btn sm" }, "Usar");
    if (!d.current && d.id !== "atual") btn.addEventListener("click", () => busy(btn, async () => {
      try { renderRoute(await invoke("dns_set", { id: d.id })); toast(`DNS trocado para ${d.name}.`); $("#btn-dns-prior").hidden = false; dnsList.forEach((x) => (x.current = x.id === d.id)); renderDns(); }
      catch (x) { toast(errText(x), "bad"); }
    }));
    return h("div", { class: `dns ${i === 0 && d.ms != null ? "best" : ""}` },
      h("div", {}, h("b", {}, d.name, i === 0 && d.ms != null ? h("span", { class: "chip small dot" }, "Mais rápido") : null), h("small", {}, `${d.servers.join(" · ")} — ${d.note}`)),
      h("div", { class: "bar" }, h("i", { class: d.ms == null ? "" : "green", style: `width:${d.ms == null ? 100 : Math.max(4, d.ms / max * 100)}%` })),
      h("span", { class: "mono ms" }, d.ms == null ? "falhou" : `${d.ms.toFixed(1).replace(".", ",")} ms${d.lost ? ` (${d.lost} perdidos)` : ""}`), btn);
  }));
}
$("#btn-bench").addEventListener("click", (e) => busy(e.currentTarget, async () => {
  $("#dns-list").replaceChildren(h("p", { class: "muted" }, "Medindo… leva uns 5 segundos."));
  try { dnsList = await invoke("dns_bench"); renderDns(); } catch (x) { toast(errText(x), "bad"); }
}));
const dnsTo = (id, msg) => (e) => busy(e.currentTarget, async () => {
  try { renderRoute(await invoke("dns_set", { id })); toast(msg); if (id === "anterior") $("#btn-dns-prior").hidden = true; else $("#btn-dns-prior").hidden = false; dnsList = []; loadNetwork(); }
  catch (x) { toast(errText(x), "bad"); }
});
$("#btn-dns-auto").addEventListener("click", dnsTo("auto", "DNS automático (do roteador)."));
$("#btn-dns-prior").addEventListener("click", dnsTo("anterior", "DNS de antes restaurado."));

/* ----------------------------------------------------------- limpeza */
const CL_TABS = [["files", "Arquivos"], ["startup", "Inicialização"], ["appx", "Apps de fábrica"]];
let clTab = "files";
let cleanSel = new Set(["temp", "wu", "dumps", "thumbs", "dns", "launchers"]);
let cleanList = [];
let startupList = [];
let appxList = null;
let appxSel = new Set();

async function loadClean() {
  renderClTabs();
  try {
    settings = settings || await invoke("settings_get");
    $("#auto-clean").value = String(settings.auto_clean_min || 0);
  } catch {}
  scanClean();
  invoke("startup_list").then((l) => { startupList = l; renderStartup(); renderClTabs(); }).catch((e) => toast(errText(e), "bad"));
}

function renderClTabs() {
  const n = { files: cleanList.length ? fmtBytes(cleanList.reduce((a, t) => a + t.bytes, 0)) : "…", startup: `${startupList.filter((s) => s.enabled).length}`, appx: appxList ? `${appxList.filter((a) => a.installed).length}` : "" };
  $("#cl-tabs").replaceChildren(...CL_TABS.map(([id, label]) => h("button", { class: `pill ${clTab === id ? "active" : ""}`, onclick: () => {
    clTab = id;
    $("#cl-files").hidden = id !== "files"; $("#cl-startup").hidden = id !== "startup"; $("#cl-appx").hidden = id !== "appx";
    $("#btn-scan").hidden = $("#btn-clean").hidden = id !== "files";
    $("#cl-total").hidden = id !== "files";
    if (id === "appx" && !appxList) loadAppx();
    renderClTabs();
  } }, label, h("span", { class: "n" }, n[id]))));
}

async function scanClean() {
  $("#cl-total").textContent = "Analisando…";
  try { cleanList = await invoke("clean_scan"); } catch (e) { toast(errText(e), "bad"); }
  renderClean(); renderClTabs();
}
const GROUPS = [["sistema", "Windows"], ["jogos", "Jogos e launchers"], ["navegadores", "Navegadores"]];
function renderClean() {
  const total = cleanList.filter((t) => cleanSel.has(t.id)).reduce((a, t) => a + t.bytes, 0);
  $("#cl-total").textContent = `${fmtBytes(total)} selecionados`;
  const item = (t) => h("button", { class: `check ${cleanSel.has(t.id) ? "on" : ""}`, role: "checkbox", "aria-checked": String(cleanSel.has(t.id)),
    onclick: () => { cleanSel.has(t.id) ? cleanSel.delete(t.id) : cleanSel.add(t.id); renderClean(); } },
    h("span", { class: "box", html: ICON.check }), h("span", {}, h("b", {}, t.title, t.warn ? h("span", { class: "chip small warn" }, "Atenção") : null), h("small", {}, t.desc)),
    h("span", { class: "size" }, t.id === "dns" ? "" : fmtBytes(t.bytes)));
  const groups = [h("div", { class: "line sel" },
    h("button", { class: "link", onclick: () => { cleanList.forEach((t) => !t.warn && cleanSel.add(t.id)); renderClean(); } }, "Marcar os seguros"),
    h("button", { class: "link", onclick: () => { cleanSel.clear(); renderClean(); } }, "Desmarcar tudo"))];
  for (const [g, label] of GROUPS) {
    const l = cleanList.filter((t) => t.group === g);
    if (l.length) groups.push(h("h2", { class: "section" }, label), h("div", { class: "checks" }, l.map(item)));
  }
  $("#cl-list").className = "";
  $("#cl-list").replaceChildren(...groups);
}
$("#btn-scan").addEventListener("click", (e) => busy(e.currentTarget, scanClean));
$("#btn-clean").addEventListener("click", async (e) => {
  const ids = [...cleanSel];
  if (!ids.length) return toast("Selecione o que limpar.");
  const sel = cleanList.filter((t) => cleanSel.has(t.id));
  if (sel.some((t) => t.warn) && !(await ask("Apagar cache de shaders?", "Os jogos vão recompilar os shaders na próxima vez que abrirem: as primeiras partidas podem engasgar e o carregamento demora mais.", "Apagar"))) return;
  if (sel.some((t) => t.id === "recycle") && !(await ask("Esvaziar a Lixeira?", "Os arquivos da Lixeira serão apagados de vez.", "Esvaziar"))) return;
  await busy(e.currentTarget, async () => {
    const freed = await invoke("clean_run", { ids });
    toast(`${fmtBytes(freed)} liberados.`);
    await scanClean();
  });
});
$("#auto-clean").addEventListener("change", async (e) => {
  settings = await invoke("auto_clean_set", { minutes: Number(e.target.value) });
  toast(settings.auto_clean_min ? `Temporários e relatórios de falha serão limpos a cada ${settings.auto_clean_min} min.` : "Limpeza automática desligada.");
});

function renderStartup() {
  $("#st-list").replaceChildren(...(startupList.length ? startupList.map((s, i) => h("div", { class: `row ${s.enabled ? "on" : ""}`, style: `animation-delay:${Math.min(i, 12) * 22}ms` },
    h("div", {}, h("h3", {}, s.name, h("span", { class: "chip small" }, s.scope)), h("p", { class: "cmd", title: s.command }, s.command)),
    toggle(s.enabled, s.name, async (next) => { startupList = await invoke("startup_set", { id: s.id, on: next }); renderStartup(); renderClTabs(); })))
    : [h("p", { class: "empty" }, "Nenhum programa abre com o Windows.")]));
}

async function loadAppx() {
  $("#ax-list").replaceChildren(h("p", { class: "muted" }, "Conferindo os apps instalados…"));
  try { appxList = await invoke("appx_list"); } catch (e) { toast(errText(e), "bad"); appxList = []; }
  renderAppx(); renderClTabs();
}
function renderAppx() {
  const list = [...appxList].sort((a, b) => b.installed - a.installed);
  $("#ax-list").replaceChildren(...list.map((a) => h("button", { class: `check ${appxSel.has(a.pkg) ? "on" : ""} ${a.installed ? "" : "gone"}`, role: "checkbox", "aria-checked": String(appxSel.has(a.pkg)), disabled: !a.installed,
    onclick: () => { appxSel.has(a.pkg) ? appxSel.delete(a.pkg) : appxSel.add(a.pkg); renderAppx(); } },
    h("span", { class: "box", html: ICON.check }), h("span", {}, h("b", {}, a.name, a.warn ? h("span", { class: "chip small warn" }, "Atenção") : null), h("small", {}, a.desc)),
    h("span", { class: "size" }, a.installed ? "" : "Removido"))));
}
$("#btn-appx").addEventListener("click", async (e) => {
  const pkgs = [...appxSel];
  if (!pkgs.length) return toast("Selecione os apps.");
  const names = appxList.filter((a) => appxSel.has(a.pkg)).map((a) => a.name);
  if (!(await ask("Remover apps", `Vai remover: ${names.join(", ")}.\n\nDá para reinstalar qualquer um pela Microsoft Store.`, "Remover"))) return;
  await busy(e.currentTarget, async () => {
    try { appxList = await invoke("appx_remove", { pkgs }); appxSel.clear(); renderAppx(); renderClTabs(); toast(`${plural(pkgs.length, "app removido", "apps removidos")}.`); }
    catch (x) { toast(errText(x), "bad"); }
  });
});

/* ----------------------------------------------------------- ferramentas */
async function loadTools() {
  try {
    const [tm, auto] = await Promise.all([invoke("timer_info"), invoke("autostart_get")]);
    renderTimer(tm);
    $("#autostart").setAttribute("aria-checked", String(auto));
    renderPlans(await invoke("power_plans"));
    loadHistory();
  } catch (e) { toast(errText(e), "bad"); }
}

function renderTimer(tm) {
  $("#tm-now").textContent = `Agora ${fmtMs(tm.current_ms)}`;
  $$("#tm-seg button").forEach((b) => b.classList.toggle("on", Number(b.dataset.v) === tm.requested));
}
$$("#tm-seg button").forEach((b) => b.addEventListener("click", async () => {
  const tm = await invoke("timer_set", { value: Number(b.dataset.v) });
  renderTimer(tm); pollLive();
  toast(tm.requested ? `Timer fixado em ${fmtMs(tm.requested / 10000)} enquanto o Benevol estiver aberto.` : "Timer de volta ao padrão do Windows.");
}));
$("#btn-sleep").addEventListener("click", (e) => busy(e.currentTarget, async () => {
  try {
    const r = await invoke("sleep_test");
    $("#sleep-out").textContent = `Pedido 1 ms, dormiu em média ${fmtMs(r.avg_ms)} (pior ${fmtMs(r.max_ms)}). ${r.avg_ms < 1.2 ? "Ótimo." : r.avg_ms < 2.2 ? "Bom." : "Impreciso: fixe o timer em 0,5 ms."}`;
  } catch (x) { toast(errText(x), "bad"); }
}));

$("#autostart").addEventListener("click", async (e) => {
  const sw = e.currentTarget;
  sw.classList.add("busy");
  try { sw.setAttribute("aria-checked", String(await invoke("autostart_set", { on: sw.getAttribute("aria-checked") !== "true" }))); }
  catch (x) { toast(errText(x), "bad"); }
  sw.classList.remove("busy");
});

function renderPlans(plans) {
  $("#pw-list").replaceChildren(...plans.map((p) => h("button", { class: `plan ${p.active ? "on" : ""}`, onclick: async () => {
    try { renderPlans(await invoke("power_set", { guid: p.guid })); toast(`Plano "${p.name}" ativo.`); } catch (x) { toast(errText(x), "bad"); }
  } }, p.name, p.active ? h("span", { class: "chip small ok" }, "Ativo") : null)));
}
$("#btn-plan").addEventListener("click", (e) => busy(e.currentTarget, async () => {
  try { renderPlans(await invoke("power_create")); toast("Benevol Performance criado e ativo."); } catch (x) { toast(errText(x), "bad"); }
}));

/* ----------------------------------------------------------- apps */
const APPS = [
  ["Essenciais para jogos", [
    ["Microsoft.DirectX", "DirectX (June 2010)", "DLLs antigas que muitos jogos ainda pedem", "#fff"],
    ["Microsoft.VCRedist.2015+.x64", "Visual C++ 2015-2022", "Runtime usado pela maioria dos jogos", "#fff"],
    ["Microsoft.DotNet.DesktopRuntime.8", ".NET 8 Desktop", "Runtime de apps e launchers", "#fff"],
  ]],
  ["Lojas e launchers", [
    ["Valve.Steam", "Steam", "Loja e biblioteca da Valve", "#c7d5e0"],
    ["EpicGames.EpicGamesLauncher", "Epic Games", "Loja da Epic", "#e6e6e6"],
    ["Ubisoft.Connect", "Ubisoft Connect", "Launcher da Ubisoft", "#9ab8ff"],
    ["ElectronicArts.EADesktop", "EA app", "Launcher da EA", "#ff8a8a"],
  ]],
  ["Comunicação e mídia", [
    ["Discord.Discord", "Discord", "Voz e chat", "#a5adff"],
    ["OBSProject.OBSStudio", "OBS Studio", "Gravar e transmitir", "#d0d0d0"],
    ["VideoLAN.VLC", "VLC", "Player de vídeo", "#ffb36b"],
  ]],
  ["Navegadores", [
    ["Google.Chrome", "Google Chrome", "", "#9fd2ff"],
    ["Brave.Brave", "Brave", "", "#ffad8a"],
    ["Mozilla.Firefox", "Firefox", "", "#ffb470"],
  ]],
  ["Ferramentas", [
    ["7zip.7zip", "7-Zip", "Compactador de arquivos", "#d9d9d9"],
    ["Guru3D.Afterburner", "MSI Afterburner", "Overclock e monitor de FPS", "#ff9a9a"],
    ["REALiX.HWiNFO", "HWiNFO", "Sensores e temperaturas", "#9ff0c4"],
    ["CPUID.CPU-Z", "CPU-Z", "Detalhes do hardware", "#b8c8ff"],
    ["Notepad++.Notepad++", "Notepad++", "Editor de texto", "#bdf0a0"],
  ]],
];
let installedText = null;

async function loadApps() {
  renderApps();
  loadDiscord();
  if (!tweaks.length) try { await refreshTweaks(); } catch {}
  renderBrowsers();
  try { installedText = (await invoke("apps_installed")).toLowerCase(); } catch { installedText = ""; }
  renderApps();
}

function renderBrowsers() {
  const list = tweaks.filter((t) => t.cat === "apps");
  $("#br-list").replaceChildren(...list.map((t) => h("div", { class: `row ${t.state === "on" ? "on" : ""} ${t.state === "na" ? "na" : ""}` },
    h("div", {}, h("h3", {}, t.title), h("p", {}, t.state === "na" ? t.why : t.desc)),
    toggle(t.state === "on", t.title, async () => { Object.assign(t, await invoke("tweak_set", { id: t.id, on: t.state !== "on" })); renderBrowsers(); }, t.state === "na"))));
}

function renderApps() {
  const total = APPS.reduce((a, [, l]) => a + l.length, 0);
  const have = installedText == null ? null : APPS.flatMap(([, l]) => l).filter(([id]) => installedText.includes(id.toLowerCase())).length;
  $("#ap-count").textContent = have == null ? "Verificando o que já está instalado…" : `${have} de ${total} instalados`;
  $("#ap-groups").replaceChildren(...APPS.map(([group, list]) => h("div", { class: "ap-group" }, h("h2", {}, group),
    h("div", { class: "ap-grid" }, list.map(([id, name, desc, color], i) => {
      const has = installedText?.includes(id.toLowerCase());
      const btn = has ? h("span", { class: "chip small ok" }, "Instalado")
        : h("button", { class: "btn", disabled: installedText == null }, "Instalar");
      if (!has) btn.addEventListener("click", () => busy(btn, async () => {
        try { toast(`${name}: ${await invoke("app_install", { id })}`); installedText += ` ${id.toLowerCase()}`; renderApps(); }
        catch (x) { toast(`${name}: ${errText(x)}`, "bad"); }
      }));
      return h("div", { class: "app-tile", style: `animation-delay:${i * 30}ms` },
        h("span", { class: "ico", style: `background:${color}` }, name.replace(/^[^A-Za-z0-9]+/, "").slice(0, 1)),
        h("span", {}, h("b", {}, name), desc ? h("small", {}, desc) : null),
        h("div", { class: "act" }, btn));
    })))));
}

const DC = [
  ["hw_accel", "Aceleração por hardware", "Desligar tira o Discord da placa de vídeo: mais GPU livre para o jogo."],
  ["open_on_startup", "Abrir com o Windows", "Desligue se você abre o Discord só quando precisa."],
  ["skip_updates", "Pular a atualização ao abrir", "O Discord abre mais rápido; ele ainda atualiza em segundo plano."],
];
async function loadDiscord() {
  try { renderDiscord(await invoke("discord_get")); } catch (e) { toast(errText(e), "bad"); }
}
function renderDiscord(d) {
  const chip = $("#dc-chip");
  chip.textContent = !d.found ? "Não instalado" : d.running ? "Aberto agora" : "Fechado";
  chip.className = `chip ${!d.found ? "" : d.running ? "warn" : "ok"}`;
  $("#dc-list").replaceChildren(...DC.map(([key, title, desc]) => h("div", { class: "row" }, h("div", {}, h("h3", {}, title), h("p", {}, desc)),
    toggle(d[key], title, async () => { renderDiscord(await invoke("discord_set", { key, on: !d[key] })); toast("Discord ajustado."); }, !d.found))));
}

/* ----------------------------------------------------------- início */
go("home");
