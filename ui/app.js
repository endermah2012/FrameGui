// FrameGui UI logic. Talks to the Rust backend via Tauri invoke/event API.

// Defensive: if the Tauri API is missing (e.g. opened as a plain file), show
// a readable error instead of dying on line 1.
const hasTauri = typeof window.__TAURI__ !== "undefined";
const invoke = hasTauri
  ? window.__TAURI__.core.invoke
  : async () => { throw new Error("Tauri API недоступен — запускайте framegui.exe, а не index.html"); };
const listen = hasTauri
  ? window.__TAURI__.event.listen
  : async () => {};

const SETTINGS_KEY = "framegui.settings";

function loadSettings() {
  try {
    return JSON.parse(localStorage.getItem(SETTINGS_KEY)) || {};
  } catch {
    return {};
  }
}

function saveSettings(s) {
  localStorage.setItem(SETTINGS_KEY, JSON.stringify(s));
}

const state = {
  game: null,        // { inventory, assembly }
  worldstate: null,
  tab: "inventory",
  prime: "all",      // all | prime | nonprime
  query: "",
};

// ---------- helpers ----------

const $ = (sel) => document.querySelector(sel);

function fmt(n) {
  return Number(n ?? 0).toLocaleString("ru-RU");
}

function prettyName(type) {
  if (!type) return "?";
  const segs = type.split("/").filter(Boolean);
  let last = segs[segs.length - 1] || type;
  // Keep one more segment when it disambiguates (e.g. Mod subtypes are fine
  // without it; weapon names like "CernosPrimeBow" are single segments).
  let s = last
    .replace(/([a-z0-9])([A-Z])/g, "$1 $2")
    .replace(/([A-Z]+)([A-Z][a-z])/g, "$1 $2");
  return s;
}

function isPrime(typeOrName) {
  return /prime/i.test(typeOrName || "");
}

function matchesPrimeFilter(type) {
  if (state.prime === "all") return true;
  const p = isPrime(type);
  return state.prime === "prime" ? p : !p;
}

function norm(s) {
  return (s || "").toLowerCase();
}

function countdown(expiryIso) {
  if (!expiryIso) return null;
  const diff = new Date(expiryIso).getTime() - Date.now();
  if (isNaN(diff)) return null;
  const abs = Math.abs(diff);
  const d = Math.floor(abs / 86400000);
  const h = Math.floor((abs % 86400000) / 3600000);
  const m = Math.floor((abs % 3600000) / 60000);
  const s = Math.floor((abs % 60000) / 1000);
  const core = d > 0 ? `${d}д ${h}ч ${m}м` : h > 0 ? `${h}ч ${m}м ${s}с` : `${m}м ${s}с`;
  return { text: diff >= 0 ? core : `-${core}`, over: diff < 0 };
}

function setStatus(text) {
  $("#status").textContent = text;
}

function showError(msg) {
  const el = $("#error");
  if (!msg) {
    el.hidden = true;
    return;
  }
  el.textContent = msg;
  el.hidden = false;
}

function esc(s) {
  const div = document.createElement("div");
  div.textContent = s ?? "";
  return div.innerHTML;
}

// ---------- data loading ----------

async function loadState() {
  setStatus("чтение кэша…");
  const s = loadSettings();
  try {
    state.game = await invoke("get_state", {
      cachePath: s.cachePath || null,
      keyHex: s.keyHex || null,
      ivHex: s.ivHex || null,
    });
    showError(null);
    setStatus("обновлено " + new Date().toLocaleTimeString("ru-RU"));
    // Point the file watcher at the directory we actually read from.
    try {
      const info = await invoke("cache_info", { cachePath: s.cachePath || null });
      const dir = info.path.replace(/[\\/][^\\/]*$/, "");
      invoke("watch_dir", { dir });
      state.cacheInfo = info;
    } catch { /* non-critical */ }
  } catch (e) {
    showError(String(e));
    setStatus("ошибка");
  }
}

async function loadWorldstate(force = false) {
  try {
    state.worldstate = await invoke("get_worldstate", { force });
  } catch (e) {
    // Worldstate is non-critical; keep previous data.
    console.warn("worldstate:", e);
  }
}

// ---------- renderers ----------

function renderInventory() {
  const inv = state.game?.inventory;
  const page = $("#tab-inventory");
  if (!inv) {
    page.innerHTML = `<div class="empty">Кэш не загружен</div>`;
    return;
  }

  const q = norm(state.query);
  let shown = 0;

  const stat = (label, value, cls = "") =>
    `<div class="stat"><div class="label">${label}</div><div class="value ${cls}">${value}</div></div>`;

  let html = `<div class="summary">
    ${stat("Уровень", inv.playerLevel ?? "—")}
    ${stat("Кредиты", fmt(inv.credits), "gold")}
    ${stat("Платина", fmt(inv.platinum), "plat")}
    ${stat("Модов", `${fmt(inv.mods?.reduce((a, m) => a + m.itemCount, 0))} шт / ${inv.mods?.length ?? 0} видов`)}
    ${stat("Экипировка", inv.equipment?.length ?? 0)}
  </div>`;

  const stackSection = (title, stacks) => {
    const list = (stacks || []).filter((s) => !q || norm(prettyName(s.itemType)).includes(q));
    if (!list.length) return "";
    shown += list.length;
    const items = list
      .map(
        (s) => `<div class="item"><span class="name" title="${esc(s.itemType)}">${esc(prettyName(s.itemType))}</span>
          <span class="count">${fmt(s.itemCount)}</span></div>`
      )
      .join("");
    return `<h2 class="section">${title} (${list.length})</h2><div class="grid">${items}</div>`;
  };

  html += stackSection("Моды", inv.mods);
  html += stackSection("Расходники", inv.consumables);
  html += stackSection("Прочее", inv.misc);

  const quests = inv.quests || [];
  const done = quests.filter((x) => x.completed).length;
  html += `<h2 class="section">Квесты</h2><div class="grid"><div class="item"><span class="name">Выполнено</span><span class="count">${done} / ${quests.length}</span></div></div>`;

  page.innerHTML = html || `<div class="empty">Ничего не найдено</div>`;
  $("#counter").textContent = q ? `найдено: ${shown}` : "";
}

const CATEGORY_LABELS = {
  Warframes: "Варфреймы",
  Pistols: "Пистолеты",
  "Primary Weapons": "Первичное оружие",
  "Secondary Weapons": "Вторичное оружие",
  Rifles: "Винтовки",
  Shotguns: "Дробовики",
  "Long Guns": "Длинное оружие",
  Melee: "Ближний бой",
  Sentinels: "Стражи",
  "Sentinel Weapons": "Оружие стражей",
  Archwings: "Арквинги",
  "Archwing Primary": "Арквинг: основное",
  "Archwing Melee": "Арквинг: ближний бой",
  "Archwing Suits": "Костюмы арквинга",
  "Archwing Weapons": "Оружие арквинга",
  "Operator Amps": "Ампулы",
  "Operator Suits": "Костюмы оператора",
  Kavor: "Каво (K-Drive)",
  Kulstar: "Кулстар (K-Drive)",
  Zanukas: "Занука (K-Drive)",
  Scoops: "Скоуп (K-Drive)",
  Raptors: "Раптор (K-Drive)",
  Horses: "Кайт",
  Robots: "Роботы",
};
const CATEGORY_ORDER = Object.keys(CATEGORY_LABELS);

function categoryLabel(cat) {
  return CATEGORY_LABELS[cat] || cat || "Прочее";
}

function renderLoadout() {
  const inv = state.game?.inventory;
  const page = $("#tab-loadout");
  if (!inv) {
    page.innerHTML = `<div class="empty">Кэш не загружен</div>`;
    return;
  }
  const q = norm(state.query);
  const byCategory = {};
  for (const it of inv.equipment || []) {
    (byCategory[it.category] ||= []).push(it);
  }
  let html = "";
  let shown = 0;

  const cats = [...CATEGORY_ORDER.filter((c) => byCategory[c]), ...Object.keys(byCategory).filter((c) => !CATEGORY_ORDER.includes(c))];
  for (const cat of cats) {
    const items = (byCategory[cat] || []).filter(
      (it) => matchesPrimeFilter(it.itemType) && (!q || norm(prettyName(it.itemType)).includes(q))
    );
    if (!items.length) continue;
    shown += items.length;
    const cards = items
      .map((it) => {
        const xp = it.xp >= 1000000 ? (it.xp / 1000000).toFixed(1) + "M" : it.xp >= 1000 ? Math.round(it.xp / 1000) + "K" : it.xp;
        return `<div class="item eq ${isPrime(it.itemType) ? "prime" : ""}">
          <span class="name" title="${esc(it.itemType)}">${esc(prettyName(it.itemType))}</span>
          <span class="xp">${fmt(it.xp)} XP</span>
        </div>`;
      })
      .join("");
    html += `<h2 class="section">${esc(categoryLabel(cat))} (${items.length})</h2><div class="grid">${cards}</div>`;
  }
  page.innerHTML = html || `<div class="empty">Ничего не найдено</div>`;
  $("#counter").textContent = shown ? `показано: ${shown}` : "";
}

const KIND_LABELS = { warframe: "Варфреймы", weapon: "Оружие", sentinel: "Компаньоны", other: "Прочее" };

function renderAssembly() {
  const asm = state.game?.assembly;
  const page = $("#tab-assembly");
  if (!asm) {
    page.innerHTML = `<div class="empty">Кэш не загружен</div>`;
    return;
  }
  const q = norm(state.query);
  let shown = 0;
  let html = "";

  for (const kind of ["warframe", "weapon", "sentinel", "other"]) {
    const sets = asm.sets
      .filter((s) => s.kind === kind)
      .filter((s) => s.parts.length > 0 || s.blueprint)
      .filter((s) => matchesPrimeFilter(s.name) && (!q || norm(s.name).includes(q) || s.parts.some((p) => norm(p.label).includes(q))));
    if (!sets.length) continue;
    shown += sets.length;

    const cards = sets
      .map((s) => {
        const badges = [
          s.assembled ? `<span class="badge ok">собрано</span>` : "",
          s.blueprint && !s.assembled ? `<span class="badge bp">чертёж</span>` : "",
          s.prime ? `<span class="badge prime">Prime</span>` : "",
        ].join("");
        const parts = s.parts
          .map(
            (p) =>
              `<li class="owned">${esc(p.label)} <span class="qty">×${fmt(p.count)}</span></li>`
          )
          .join("");
        const missing = s.missing.map((m) => `<li class="missing">${esc(m)}</li>`).join("");
        return `<div class="card">
          <h3>${esc(s.name)}${badges}</h3>
          <ul class="parts">${parts}${missing}</ul>
        </div>`;
      })
      .join("");
    html += `<h2 class="section">${KIND_LABELS[kind]} (${sets.length})</h2>
      <div class="grid" style="grid-template-columns:repeat(auto-fill,minmax(300px,1fr))">${cards}</div>`;
  }
  page.innerHTML = html || `<div class="empty">Нет собираемых предметов с частями или чертежами</div>`;
  $("#counter").textContent = shown ? `наборов: ${shown}` : "";
}

const CYCLE_META = [
  ["earthCycle", "Земля", (c) => (c.isDay ? "День" : "Ночь")],
  ["cetusCycle", "Орб Валлис", (c) => (c.isDay ? "День" : "Ночь")],
  ["vallisCycle", "Равнины Эйдолон", (c) => (c.isDay ? "День" : "Ночь")],
  ["cambionCycle", "Деймос", (c) => (c.isDay ? "День" : "Ночь")],
  ["zarimanCycle", "Зариман", (c) => (c.isCorpus ? "Грусс" : "Corpus")],
  ["duviriCycle", "Дувари", (c) => ({ anger: "Гнев", chaos: "Хаос", calm: "Спокойствие", gloom: "Мрак", all: "Все" })[c.state] || c.state],
];

const TIER_RU = { Ancient: "Древний (A)", Radiant: "Сияющий (R)", Refinement: "Рафинированный", Flawless: "Безупречный", Exceptional: "Исключительный", Intergalactic: "межгалактический" };

function renderTimers() {
  const ws = state.worldstate;
  const page = $("#tab-timers");
  if (!ws) {
    page.innerHTML = `<div class="empty">Загрузка таймеров… (нужен интернет)</div>`;
    return;
  }
  let html = "";

  // Cycles
  html += `<h2 class="section">Циклы планет</h2><div class="cycle-row">`;
  for (const [key, where, fmtState] of CYCLE_META) {
    const c = ws[key];
    if (!c) continue;
    const st = fmtState(c);
    const eta = countdown(c.expiry);
    const cls = /Ночь|Груз|Гнев|Хаос|Мрак/.test(st) ? "night" : "day";
    html += `<div class="cycle"><div class="where">${where}</div>
      <div class="state ${cls}">${esc(st)}</div>
      <div class="eta">${eta ? eta.text : ""}</div></div>`;
  }
  html += `</div>`;

  // Events
  const events = ws.events || [];
  if (events.length) {
    html += `<h2 class="section">События</h2><div class="timer-grid">` + events
      .map((e) => {
        const eta = countdown(e.expiry);
        return `<div class="card timer"><div class="title">${esc(e.description || e.tag || "Событие")}</div>
          <div class="sub">${esc(e.node || "")} ${e.tooltip ? "· " + esc(e.tooltip) : ""}</div>
          ${eta ? `<div class="eta ${eta.over ? "over" : ""}">${eta.text}</div>` : ""}</div>`;
      })
      .join("") + `</div>`;
  }

  // Fissures
  const fiss = ws.fissures || [];
  if (fiss.length) {
    html += `<h2 class="section">Разломы (${fiss.length})</h2><div class="timer-grid">` + fiss
      .slice(0, 40)
      .map((f) => {
        const eta = countdown(f.expiry);
        return `<div class="card timer"><div class="title">${esc(TIER_RU[f.tier] || f.tier || "")} · ${esc(f.missionType || "")}</div>
          <div class="sub">${esc(f.node || "")} · ${esc(f.enemy || "")}</div>
          ${eta ? `<div class="eta ${eta.over ? "over" : ""}">${eta.text}</div>` : ""}</div>`;
      })
      .join("") + `</div>`;
  }

  // Sortie
  const sortie = ws.sortie;
  if (sortie) {
    const eta = countdown(sortie.expiry);
    const variants = (sortie.variants || [])
      .map((v) => `<div class="sub">${esc(v.missionType || "")} — ${esc(v.modifier || "")} ${esc(v.missionModifier || "")}</div>`)
      .join("");
    html += `<h2 class="section">Рейд</h2><div class="card timer"><div class="title">${esc(sortie.region || "")}</div>${variants}
      ${eta ? `<div class="eta ${eta.over ? "over" : ""}">${eta.text}</div>` : ""}</div>`;
  }

  // Daily deals / flash sales
  const deals = [...(ws.dailyDeals || []), ...(ws.flashSales || [])];
  if (deals.length) {
    html += `<h2 class="section">Предложения</h2><div class="timer-grid">` + deals
      .map((d) => {
        const eta = countdown(d.expiry);
        return `<div class="card timer"><div class="title">${esc(d.item || "")} −${d.discount ?? d.save ?? 0}%</div>
          <div class="sub">${d.salePrice ?? ""} / <s>${d.originalPrice ?? d.regularPrice ?? ""}</s></div>
          ${eta ? `<div class="eta ${eta.over ? "over" : ""}">${eta.text}</div>` : ""}</div>`;
      })
      .join("") + `</div>`;
  }

  // Trader
  const trader = ws.voidTrader || ws.vaultTrader;
  if (trader && trader.expiry) {
    const eta = countdown(trader.expiry);
    const eta2 = trader.activation ? countdown(trader.activation) : null;
    html += `<h2 class="section">Торговец</h2><div class="card timer">
      <div class="title">${esc(trader.character || "Baro Ki'Teer")}</div>
      <div class="sub">${esc(trader.location || "")}</div>
      <div class="eta">${eta2 ? `прибытие: ${eta2.text}` : ""} ${eta ? `· убытие: ${eta.text}` : ""}</div></div>`;
  }

  // News
  const news = (ws.news || []).slice(0, 8);
  if (news.length) {
    html += `<h2 class="section">Новости</h2><div class="timer-grid">` + news
      .map(
        (n) => `<div class="card timer"><div class="sub" style="font-size:13px;color:var(--text)">${esc(n.message || "")}</div>
          ${n.link ? `<a href="${esc(n.link)}" onclick="return false">${esc(n.link)}</a>` : ""}</div>`
      )
      .join("") + `</div>`;
  }

  page.innerHTML = html;
}

// ---------- settings ----------

function renderSettings() {
  const page = $("#tab-settings");
  const s = loadSettings();
  const info = state.cacheInfo || {};
  const modified = info.modified
    ? new Date(info.modified * 1000).toLocaleString("ru-RU")
    : "—";
  const sizeKb = info.bytes ? Math.round(info.bytes / 1024).toLocaleString("ru-RU") : "—";

  page.innerHTML = `
    <h2 class="section">Кэш AlecaFrame</h2>
    <div class="settings-card">
      <p class="hint">FrameGui читает только этот файл, ничего не записывает и не обращается к памяти игры.</p>
      <div class="field"><label>Путь к lastData.dat (пусто = найти автоматически)</label>
        <input id="set-cache" type="text" placeholder="${esc(info.path || "%LOCALAPPDATA%\\AlecaFrame\\lastData.dat")}" value="${esc(s.cachePath || "")}"></div>
      <div class="field"><label>AES-ключ (hex, 32 символа; пусто = стандартный)</label>
        <input id="set-key" type="text" placeholder="4c454f2d414c454309454f2d414c4543" value="${esc(s.keyHex || "")}"></div>
      <div class="field"><label>AES-IV (hex, 32 символа; пусто = стандартный)</label>
        <input id="set-iv" type="text" placeholder="313246474233362d4c45332d713d2f00" value="${esc(s.ivHex || "")}"></div>
      <div class="btn-row">
        <button id="set-save" class="btn">Сохранить и перечитать</button>
        <button id="set-reset" class="btn ghost">Сбросить</button>
      </div>
      <p class="hint">Текущий файл: <b>${esc(info.path || "не найден")}</b><br>
      Изменён: ${modified} · Размер: ${sizeKb} КБ</p>
    </div>

    <h2 class="section">Warframe Market</h2>
    <div class="settings-card">
      <p class="hint">Скоро: цены и ордера warframe.market. Токен будет храниться в диспетчере учётных данных Windows, а не в файлах.</p>
      <div class="field"><label>Identity токен (пока не активно)</label>
        <input id="set-market-token" type="password" disabled placeholder="будущая интеграция"></div>
    </div>

    <h2 class="section">О приложении</h2>
    <div class="settings-card">
      <p class="hint">FrameGui v0.1 — свободная альтернатива AlecaFrame. Без рекламы, без подписок, без чтения памяти игры.<br>
      Таймеры: api.warframestat.us (обновление каждые 5 минут).</p>
    </div>
  `;

  $("#set-save").addEventListener("click", async () => {
    saveSettings({
      cachePath: $("#set-cache").value.trim(),
      keyHex: $("#set-key").value.trim(),
      ivHex: $("#set-iv").value.trim(),
    });
    await loadState();
    renderSettings();
    renderAll();
  });
  $("#set-reset").addEventListener("click", () => {
    localStorage.removeItem(SETTINGS_KEY);
    renderSettings();
    loadState().then(renderAll);
  });
}

// ---------- tick & wiring ----------

function tickCountdowns() {
  document.querySelectorAll(".tabpage.active .eta, .timer .eta, .cycle .eta").forEach(() => {});
  // Simplest correct approach: re-render timers tab each second only when visible.
  if (state.tab === "timers" && state.worldstate) renderTimers();
}

function renderAll() {
  $("#prime-toggle").hidden = !(state.tab === "loadout" || state.tab === "assembly");
  if (state.tab === "inventory") renderInventory();
  else if (state.tab === "loadout") renderLoadout();
  else if (state.tab === "assembly") renderAssembly();
  else if (state.tab === "timers") renderTimers();
  else if (state.tab === "settings") renderSettings();
}

document.querySelectorAll(".tab").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".tab").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".tabpage").forEach((p) => p.classList.remove("active"));
    btn.classList.add("active");
    state.tab = btn.dataset.tab;
    $(`#tab-${state.tab}`).classList.add("active");
    renderAll();
  });
});

document.querySelectorAll("#prime-toggle .seg").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll("#prime-toggle .seg").forEach((b) => b.classList.remove("active"));
    btn.classList.add("active");
    state.prime = btn.dataset.prime;
    renderAll();
  });
});

$("#search").addEventListener("input", (e) => {
  state.query = e.target.value;
  renderAll();
});

$("#refresh").addEventListener("click", async () => {
  await loadState();
  await loadWorldstate(true);
  renderAll();
});

// Live update when AlecaFrame rewrites the cache file.
listen("cache-changed", () => {
  setStatus("кэш изменён — обновляю…");
  loadState().then(renderAll);
});

// ---------- boot ----------

(async function boot() {
  try {
    renderAll();
    await loadState();
    renderAll();
    loadWorldstate().then(renderAll);
    setInterval(tickCountdowns, 1000);
    // Refresh worldstate every 5 minutes.
    setInterval(() => loadWorldstate(true).then(() => state.tab === "timers" && renderTimers()), 5 * 60 * 1000);
  } catch (e) {
    showError(String(e));
  }
})();