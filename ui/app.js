// FrameGui UI logic. Talks to the Rust backend via Tauri invoke/event API.
// Supports Russian and English (toggle in the top-right corner).

const hasTauri = typeof window.__TAURI__ !== "undefined";
const invoke = hasTauri
  ? window.__TAURI__.core.invoke
  : async () => { throw new Error("Tauri API недоступен — запускайте framegui.exe, а не index.html"); };
const listen = hasTauri
  ? window.__TAURI__.event.listen
  : async () => {};

const SETTINGS_KEY = "framegui.settings";
const LANG_KEY = "framegui.lang";

// ---------- i18n ----------

const I18N = {
  ru: {
    tab_inventory: "Инвентарь",
    tab_loadout: "Экипировка",
    tab_assembly: "Собираемое",
    tab_timers: "Таймеры",
    tab_settings: "Настройки",
    refresh: "⟳ Обновить",
    search_ph: "Поиск…",
    prime_all: "Все",
    prime_only: "Только Prime",
    loading: "Загрузка…",
    reading_cache: "чтение кэша…",
    updated: "обновлено",
    cache_changed: "кэш изменён — обновляю…",
    error_short: "ошибка",
    cache_not_loaded: "Кэш не загружен",
    worldstate_loading: "Загрузка таймеров… (нужен интернет)",
    nothing_found: "Ничего не найдено",
    found: "найдено: {n}",
    shown: "показано: {n}",
    sets_count: "наборов: {n}",
    sec_mods: "Моды",
    sec_consumables: "Расходники",
    sec_misc: "Прочее",
    sec_quests: "Квесты",
    quest_done: "выполнено {a} из {b}",
    empty_mods: "Модов нет",
    empty_consumables: "Расходников нет",
    empty_misc: "Нет записей",
    empty_equip: "Экипировка не найдена",
    empty_sets: "Нет собираемых предметов",
    badge_prime: "Prime",
    badge_owned: "В инвентаре",
    badge_build: "Можно собрать",
    kind_warframe: "Варфреймы",
    kind_weapon: "Оружие",
    kind_sentinel: "Компаньоны",
    kind_other: "Прочее",
    cyc_title: "Циклы планет",
    ev_title: "События",
    fiss_title: "Разломы",
    sortie_title: "Испытание",
    baro_title: "Baro Ki'Teer",
    baro_arrived: "Baro Ki'Teer прибыл!",
    baro_leaves: "убытие через {t}",
    baro_absent: "Baro Ki'Teer сейчас не в доке",
    timer_ends: "до конца {t}",
    d: "д", h: "ч", m: "м", s: "с",
    cache_info_now: "Сейчас читается",
    baro: "Баро",
  },
  en: {
    tab_inventory: "Inventory",
    tab_loadout: "Loadout",
    tab_assembly: "Assemblable",
    tab_timers: "Timers",
    tab_settings: "Settings",
    refresh: "⟳ Refresh",
    search_ph: "Search…",
    prime_all: "All",
    prime_only: "Prime only",
    loading: "Loading…",
    reading_cache: "reading cache…",
    updated: "updated",
    cache_changed: "cache changed — reloading…",
    error_short: "error",
    cache_not_loaded: "Cache not loaded",
    worldstate_loading: "Loading timers… (internet required)",
    nothing_found: "Nothing found",
    found: "found: {n}",
    shown: "shown: {n}",
    sets_count: "sets: {n}",
    sec_mods: "Mods",
    sec_consumables: "Consumables",
    sec_misc: "Misc",
    sec_quests: "Quests",
    quest_done: "{a} of {b} completed",
    empty_mods: "No mods",
    empty_consumables: "No consumables",
    empty_misc: "No entries",
    empty_equip: "No equipment found",
    empty_sets: "Nothing to assemble",
    badge_prime: "Prime",
    badge_owned: "In inventory",
    badge_build: "Can build",
    kind_warframe: "Warframes",
    kind_weapon: "Weapons",
    kind_sentinel: "Companions",
    kind_other: "Other",
    cyc_title: "Planet cycles",
    ev_title: "Events",
    fiss_title: "Fissures",
    sortie_title: "Sortie",
    baro_title: "Baro Ki'Teer",
    baro_arrived: "Baro Ki'Teer has arrived!",
    baro_leaves: "leaves in {t}",
    baro_absent: "Baro Ki'Teer is not in dock",
    timer_ends: "ends in {t}",
    d: "d", h: "h", m: "m", s: "s",
    cache_info_now: "Currently reading",
    baro: "Baro",
  },
};

// Category labels (equipment tab).
const CATEGORY_RU = {
  Warframes: "Варфреймы",
  Pistols: "Пистолеты",
  "Primary Weapons": "Первичное оружие",
  Secondary: "Вторичное оружие",
  "Secondary Weapons": "Вторичное оружие",
  Rifles: "Винтовки",
  Shotguns: "Дробовики",
  "Long Guns": "Длинное оружие",
  Melee: "Ближний бой",
  Sentinels: "Стражи",
  "Sentinel Weapons": "Оружие стражей",
  Kavor: "K-Drive (Kavor)",
  Kulstar: "K-Drive (Kulstar)",
  Zanukas: "K-Drive (Zanuka)",
  Scoops: "K-Drive (Scoops)",
  Raptors: "K-Drive (Raptor)",
  Horses: "Кайты",
  Robots: "Роботы",
  "Operator Amps": "Ампулы",
  "Operator Suits": "Костюмы оператора",
};
const CATEGORY_ORDER = [
  "Warframes", "Primary Weapons", "Secondary Weapons", "Melee", "Pistols",
  "Sentinels", "Sentinel Weapons", "Operator Amps", "Operator Suits",
  "Kavor", "Kulstar", "Zanukas", "Scoops", "Raptors", "Horses", "Robots",
];

// Part slot labels for the assembly tab.
const PART_LABELS = {
  ru: {
    Blueprint: "Чертёж", Neuroptics: "Нейрооптика", Chassis: "Каркас",
    Systems: "Системы", Helmet: "Шлем", Barrel: "Ствол", Receiver: "Приёмник",
    Stock: "Приклад", Blade: "Клинок", Handle: "Рукоять", Link: "Связующее звено",
    Guard: "Гарда", Hilt: "Рукоять-гарда", Stars: "Звёзды", Grip: "Рукоять",
    Limb: "Конечность", String: "Струна", Disc: "Диск", Engine: "Двигатель",
    Cerebrum: "Церебрум", Beacon: "Маяк", Head: "Голова",
    UpperLimb: "Верхняя конечность", LowerLimb: "Нижняя конечность",
    WeaponGlove: "Оружие/перчатка", LeftGauntlet: "Левый наруч",
    RightGauntlet: "Правый наруч", Gauntlet: "Наруч", Glove: "Перчатка",
    Rivet: "Заклёпка", Carapace: "Панцирь",
  },
  en: {}, // English uses the token itself.
};

function partLabel(token) {
  const map = PART_LABELS[state.lang];
  return (map && map[token]) || token;
}

function t(key, vars) {
  let s = (I18N[state.lang] && I18N[state.lang][key]) || I18N.en[key] || key;
  if (vars) for (const k of Object.keys(vars)) s = s.replaceAll(`{${k}}`, vars[k]);
  return s;
}

function locale() { return state.lang === "ru" ? "ru-RU" : "en-US"; }

function loadSettings() {
  try { return JSON.parse(localStorage.getItem(SETTINGS_KEY)) || {}; } catch { return {}; }
}
function saveSettings(s) { localStorage.setItem(SETTINGS_KEY, JSON.stringify(s)); }

const state = {
  game: null,
  worldstate: null,
  tab: "inventory",
  primeOnly: false,
  query: "",
  lang: localStorage.getItem(LANG_KEY) || "ru",
  cacheInfo: null,
};

// ---------- helpers ----------

const $ = (sel) => document.querySelector(sel);

function fmt(n) { return Number(n ?? 0).toLocaleString(locale()); }

function prettyName(type) {
  if (!type) return "?";
  const segs = type.split("/").filter(Boolean);
  const last = segs[segs.length - 1] || type;
  return last
    .replace(/([a-z0-9])([A-Z])/g, "$1 $2")
    .replace(/([A-Z]+)([A-Z][a-z])/g, "$1 $2");
}

function isPrime(name) { return /prime/i.test(name || ""); }

function norm(s) { return (s || "").toLowerCase(); }

function countdown(expiryIso) {
  if (!expiryIso) return null;
  const diff = new Date(expiryIso).getTime() - Date.now();
  if (isNaN(diff)) return null;
  const abs = Math.abs(diff);
  const d = Math.floor(abs / 86400000);
  const h = Math.floor((abs % 86400000) / 3600000);
  const m = Math.floor((abs % 3600000) / 60000);
  const s = Math.floor((abs % 60000) / 1000);
  const core = d > 0
    ? `${d}${t("d")} ${h}${t("h")} ${m}${t("m")}`
    : h > 0 ? `${h}${t("h")} ${m}${t("m")} ${s}${t("s")}` : `${m}${t("m")} ${s}${t("s")}`;
  return { text: diff >= 0 ? core : `-${core}`, over: diff < 0 };
}

function setStatus(text) { $("#status").textContent = text; }

function esc(s) {
  const div = document.createElement("div");
  div.textContent = s ?? "";
  return div.innerHTML;
}

function categoryLabel(cat) {
  return state.lang === "ru" ? (CATEGORY_RU[cat] || cat || "Прочее") : (cat || "Other");
}

// ---------- data loading ----------

async function loadState() {
  setStatus(t("reading_cache"));
  const s = loadSettings();
  try {
    state.game = await invoke("get_state", {
      cachePath: s.cachePath || null,
      keyHex: s.keyHex || null,
      ivHex: s.ivHex || null,
    });
    setStatus(`${t("updated")} ${new Date().toLocaleTimeString(locale())}`);
    try {
      const info = await invoke("cache_info", { cachePath: s.cachePath || null });
      state.cacheInfo = info;
      const dir = info.path.replace(/[\\/][^\\/]*$/, "");
      invoke("watch_dir", { dir });
      const nowEl = $("#set-cache-now");
      if (nowEl) nowEl.textContent = info.path || "—";
      const mtime = info.modified ? new Date(info.modified * 1000).toLocaleString(locale()) : "—";
      const sizeKb = info.bytes ? Math.round(info.bytes / 1024).toLocaleString(locale()) : "—";
      $("#cache-info").textContent = `${info.path || "—"} · ${sizeKb} КБ · ${mtime}`;
    } catch { /* non-critical */ }
  } catch (e) {
    setStatus(t("error_short"));
    $("#status").classList.add("error");
    $("#status").textContent = `${t("error_short")}: ${String(e)}`;
    return;
  }
  $("#status").classList.remove("error");
}

async function loadWorldstate(force = false) {
  try {
    state.worldstate = await invoke("get_worldstate", { force });
    renderBaroBanner();
  } catch (e) {
    console.warn("worldstate:", e);
  }
}

// ---------- baro banner ----------

function renderBaroBanner() {
  const el = $("#baro-banner");
  const trader = state.worldstate?.voidTrader;
  // Show the banner only while Baro is actually here (arrived, not left).
  const active = trader && (!trader.activation || new Date(trader.activation).getTime() <= Date.now());
  if (!active) {
    el.hidden = true;
    return;
  }
  const eta = trader.expiry ? countdown(trader.expiry) : null;
  el.hidden = false;
  el.innerHTML = `◈ ${esc(t("baro_arrived"))} · ${esc(trader.location || "")}` +
    (eta ? ` — ${esc(t("baro_leaves", { t: eta.text }))}` : "");
}

// ---------- renderers ----------

function stackSection(title, stacks, emptyMsg, q) {
  const list = (stacks || []).filter((s) => !q || norm(prettyName(s.itemType)).includes(q));
  if (!list.length) return q ? "" : `<h2 class="section">${esc(title)}</h2><div class="empty small">${esc(emptyMsg)}</div>`;
  const items = list
    .map((s) => `<div class="item"><span class="name" title="${esc(s.itemType)}">${esc(prettyName(s.itemType))}</span>
      <span class="count">${fmt(s.itemCount)}</span></div>`)
    .join("");
  return `<h2 class="section">${esc(title)} (${list.length})</h2><div class="grid">${items}</div>`;
}

function renderInventory() {
  const inv = state.game?.inventory;
  const page = $("#tab-inventory");
  if (!inv) { page.innerHTML = `<div class="empty">${esc(t("cache_not_loaded"))}</div>`; return; }

  const q = norm(state.query);
  let shown = 0;

  let html = "";
  const mods = inv.mods || [];
  shown += mods.length;
  html += stackSection(t("sec_mods"), mods, t("empty_mods"), q);
  html += stackSection(t("sec_consumables"), inv.consumables, t("empty_consumables"), q);
  html += stackSection(t("sec_misc"), inv.misc, t("empty_misc"), q);

  const quests = inv.quests || [];
  const done = quests.filter((x) => x.completed).length;
  html += `<h2 class="section">${esc(t("sec_quests"))} (${done} / ${quests.length})</h2>`;
  if (quests.length) {
    html += `<div class="grid">` + quests
      .map((x) => `<div class="item"><span class="name">${esc(prettyName(x.itemType))}</span>
        <span class="count ${x.completed ? "ok" : ""}">${x.completed ? "✓" : "…"}</span></div>`)
      .join("") + `</div>`;
  }

  page.innerHTML = html || `<div class="empty">${esc(t("nothing_found"))}</div>`;
  $("#counter").textContent = q ? t("found", { n: shown }) : "";
}

function renderLoadout() {
  const inv = state.game?.inventory;
  const page = $("#tab-loadout");
  if (!inv) { page.innerHTML = `<div class="empty">${esc(t("cache_not_loaded"))}</div>`; return; }
  const q = norm(state.query);
  const byCategory = {};
  for (const it of inv.equipment || []) (byCategory[it.category] ||= []).push(it);

  let html = "";
  let shown = 0;
  const cats = [...CATEGORY_ORDER.filter((c) => byCategory[c]),
    ...Object.keys(byCategory).filter((c) => !CATEGORY_ORDER.includes(c))];
  for (const cat of cats) {
    const items = (byCategory[cat] || []).filter(
      (it) => (!state.primeOnly || isPrime(it.itemType)) && (!q || norm(prettyName(it.itemType)).includes(q))
    );
    if (!items.length) continue;
    shown += items.length;
    const cards = items
      .map((it) => {
        const xp = it.xp >= 1000000 ? (it.xp / 1000000).toFixed(1) + "M"
          : it.xp >= 1000 ? Math.round(it.xp / 1000) + "K" : String(it.xp ?? 0);
        return `<div class="item eq ${isPrime(it.itemType) ? "prime" : ""}">
          <span class="name" title="${esc(it.itemType)}">${esc(prettyName(it.itemType))}</span>
          <span class="xp">${esc(xp)} XP</span></div>`;
      })
      .join("");
    html += `<h2 class="section">${esc(categoryLabel(cat))} (${items.length})</h2><div class="grid">${cards}</div>`;
  }
  page.innerHTML = html || `<div class="empty">${esc(q || state.primeOnly ? t("nothing_found") : t("empty_equip"))}</div>`;
  $("#counter").textContent = shown ? t("shown", { n: shown }) : "";
}

function renderAssembly() {
  const asm = state.game?.assembly;
  const page = $("#tab-assembly");
  if (!asm) { page.innerHTML = `<div class="empty">${esc(t("cache_not_loaded"))}</div>`; return; }
  const q = norm(state.query);
  let shown = 0;
  let html = "";

  const stateClass = { owned: "p-owned", blueprint: "p-bp", missing: "p-missing" };

  for (const kind of ["warframe", "weapon", "sentinel", "other"]) {
    const sets = asm.sets
      .filter((s) => s.kind === kind)
      .filter((s) => !state.primeOnly || s.prime)
      .filter((s) => !q || norm(s.name).includes(q));
    if (!sets.length) continue;
    shown += sets.length;

    const cards = sets
      .map((s) => {
        const badges = [
          s.owned ? `<span class="badge ok">${esc(t("badge_owned"))}</span>` : "",
          s.can_build ? `<span class="badge build">${esc(t("badge_build"))}</span>` : "",
          s.prime ? `<span class="badge prime">${esc(t("badge_prime"))}</span>` : "",
        ].join("");
        const parts = s.parts
          .map((p) => {
            const count = p.state === "owned" && p.count > 1 ? `<span class="qty">×${fmt(p.count)}</span>` : "";
            const mark = p.state === "owned" ? "✓" : p.state === "blueprint" ? "◻" : "·";
            return `<li class="${stateClass[p.state]}"><span class="pm">${mark}</span>${esc(partLabel(p.token))}${count}</li>`;
          })
          .join("");
        return `<div class="card set ${s.owned ? "is-owned" : ""} ${s.can_build ? "is-buildable" : ""}">
          <h3>${esc(s.name)} ${badges}</h3>
          <ul class="parts">${parts}</ul></div>`;
      })
      .join("");
    html += `<h2 class="section">${esc(t("kind_" + kind))} (${sets.length})</h2>
      <div class="grid cards-grid">${cards}</div>`;
  }
  page.innerHTML = html || `<div class="empty">${esc(t("empty_sets"))}</div>`;
  $("#counter").textContent = shown ? t("sets_count", { n: shown }) : "";
}

// ---------- timers ----------

const CYCLES = [
  {
    key: "cetusCycle", ru: "Плоскости Эйдолонов", en: "Plains of Eidolon",
    day: { ru: "День", en: "Day" }, night: { ru: "Ночь", en: "Night" },
  },
  {
    key: "vallisCycle", ru: "Орб Валлис", en: "Orb Vallis",
    day: { ru: "День", en: "Day" }, night: { ru: "Ночь", en: "Night" },
  },
  {
    key: "cambionCycle", ru: "Равнины Камбион", en: "Cambion Drift",
    day: { ru: "День", en: "Day" }, night: { ru: "Ночь", en: "Night" },
  },
];

const TIER_RU = {
  Ancient: "Древний", Radiant: "Сияющий", Refinement: "Рафинированный",
  Flawless: "Безупречный", Exceptional: "Исключительный", Intergalactic: "Межгалактический",
};

function renderTimers() {
  const ws = state.worldstate;
  const page = $("#tab-timers");
  if (!ws) { page.innerHTML = `<div class="empty">${esc(t("worldstate_loading"))}</div>`; return; }
  const L = state.lang;
  let html = "";

  // Baro (top of the tab, green while present).
  const trader = ws.voidTrader;
  if (trader) {
    const active = !trader.activation || new Date(trader.activation).getTime() <= Date.now();
    const eta = trader.expiry ? countdown(trader.expiry) : null;
    html += `<div class="card timer baro-card ${active ? "here" : ""}">
      <div class="title">${esc(t("baro_title"))}${active ? " · " + esc(t("baro_arrived")) : ""}</div>
      <div class="sub">${esc(trader.location || "")}</div>
      ${active && eta ? `<div class="eta">${esc(t("baro_leaves", { t: eta.text }))}</div>` : ""}</div>`;
  }

  // Planet cycles (Earth removed: same location as Plains of Eidolon).
  html += `<h2 class="section">${esc(t("cyc_title"))}</h2><div class="cycle-row">`;
  for (const meta of CYCLES) {
    const c = ws[meta.key];
    if (!c) continue;
    const dayish = c.isDay !== false;
    const st = (dayish ? meta.day : meta.night)[L] || (dayish ? meta.day.en : meta.night.en);
    const eta = countdown(c.expiry);
    html += `<div class="cycle"><div class="where">${esc(L === "ru" ? meta.ru : meta.en)}</div>
      <div class="state ${dayish ? "day" : "night"}">${esc(st)}</div>
      <div class="eta">${eta ? eta.text : ""}</div></div>`;
  }
  // Zariman (Grineer vs Corpus control).
  const zar = ws.zarimanCycle;
  if (zar) {
    const corpus = zar.isCorpus === true || zar.state === "corpus";
    const st = corpus ? (L === "ru" ? "Корпус" : "Corpus") : (L === "ru" ? "Гринир" : "Grineer");
    const eta = countdown(zar.expiry);
    html += `<div class="cycle"><div class="where">${L === "ru" ? "Зариман" : "Zariman"}</div>
      <div class="state ${corpus ? "day" : "night"}">${esc(st)}</div>
      <div class="eta">${eta ? eta.text : ""}</div></div>`;
  }
  // Duviri.
  const duv = ws.duviriCycle;
  if (duv) {
    const map = {
      anger: ["Гнев", "Anger"], chaos: ["Хаос", "Chaos"], calm: ["Спокойствие", "Calm"],
      gloom: ["Мрак", "Gloom"], all: ["—", "—"],
    };
    const pair = map[duv.state] || [duv.state, duv.state];
    const eta = countdown(duv.expiry);
    html += `<div class="cycle"><div class="where">${L === "ru" ? "Дувари" : "Duviri"}</div>
      <div class="state">${esc(pair[L === "ru" ? 0 : 1])}</div>
      <div class="eta">${eta ? eta.text : ""}</div></div>`;
  }
  html += `</div>`;

  // Sortie.
  const sortie = ws.sortie;
  if (sortie) {
    const eta = countdown(sortie.expiry);
    const variants = (sortie.variants || [])
      .map((v) => `<div class="sub">${esc(v.missionType || "")} — ${esc(v.modifier || "")}</div>`)
      .join("");
    html += `<h2 class="section">${esc(t("sortie_title"))}</h2>
      <div class="card timer"><div class="title">${esc(sortie.region || "")}</div>${variants}
      ${eta ? `<div class="eta ${eta.over ? "over" : ""}">${esc(t("timer_ends", { t: eta.text }))}</div>` : ""}</div>`;
  }

  // Events (not deals/news — those were removed on purpose).
  const events = ws.events || [];
  if (events.length) {
    html += `<h2 class="section">${esc(t("ev_title"))}</h2><div class="timer-grid">` + events
      .map((e) => {
        const eta = countdown(e.expiry);
        return `<div class="card timer"><div class="title">${esc(e.description || e.tag || "")}</div>
          <div class="sub">${esc(e.node || "")}</div>
          ${eta ? `<div class="eta ${eta.over ? "over" : ""}">${eta.text}</div>` : ""}</div>`;
      })
      .join("") + `</div>`;
  }

  // Fissures — collapsed by default.
  const fiss = ws.fissures || [];
  if (fiss.length) {
    html += `<details class="fissures"><summary>${esc(t("fiss_title"))} (${fiss.length})</summary>
      <div class="timer-grid">` + fiss
      .slice(0, 40)
      .map((f) => {
        const eta = countdown(f.expiry);
        const tier = L === "ru" ? (TIER_RU[f.tier] || f.tier) : f.tier;
        return `<div class="card timer"><div class="title">${esc(tier || "")} · ${esc(f.missionType || "")}</div>
          <div class="sub">${esc(f.node || "")}</div>
          ${eta ? `<div class="eta ${eta.over ? "over" : ""}">${eta.text}</div>` : ""}</div>`;
      })
      .join("") + `</div></details>`;
  }

  page.innerHTML = html;
}

// ---------- settings ----------

function wireSettings() {
  const s = loadSettings();
  const dirEl = $("#set-cache-dir");
  const keyEl = $("#set-key");
  const ivEl = $("#set-iv");
  if (dirEl) dirEl.value = s.cachePath || "";
  if (keyEl) keyEl.value = s.keyHex || "";
  if (ivEl) ivEl.value = s.ivHex || "";
  $("#set-save").addEventListener("click", async () => {
    saveSettings({
      cachePath: dirEl.value.trim(),
      keyHex: keyEl.value.trim(),
      ivHex: ivEl.value.trim(),
    });
    await loadState();
    renderAll();
  });
  $("#set-reset").addEventListener("click", () => {
    localStorage.removeItem(SETTINGS_KEY);
    dirEl.value = ""; keyEl.value = ""; ivEl.value = "";
    loadState().then(renderAll);
  });
}

// ---------- i18n application ----------

function applyI18n() {
  document.documentElement.lang = state.lang;
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    el.textContent = t(el.dataset.i18n);
  });
  document.querySelectorAll("[data-i18n-ph]").forEach((el) => {
    el.placeholder = t(el.dataset.i18nPh);
  });
  $("#lang-toggle").textContent = state.lang === "ru" ? "EN" : "RU";
  updatePrimeToggleLabel();
}

function updatePrimeToggleLabel() {
  const btn = $("#toggle-prime");
  btn.textContent = state.primeOnly ? t("prime_only") : t("prime_all");
  btn.classList.toggle("on", state.primeOnly);
}

// ---------- orchestration ----------

function renderAll() {
  const showToolbar = !["timers", "settings"].includes(state.tab);
  $(".toolbar").hidden = !showToolbar;
  $("#toggle-prime").hidden = !(state.tab === "loadout" || state.tab === "assembly");
  if (state.tab === "inventory") renderInventory();
  else if (state.tab === "loadout") renderLoadout();
  else if (state.tab === "assembly") renderAssembly();
  else if (state.tab === "timers") renderTimers();
}

document.querySelectorAll(".tab").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".tab").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".tab-panel").forEach((p) => p.classList.remove("active"));
    btn.classList.add("active");
    state.tab = btn.dataset.tab;
    $(`#tab-${state.tab}`).classList.add("active");
    renderAll();
  });
});

$("#toggle-prime").addEventListener("click", () => {
  state.primeOnly = !state.primeOnly;
  updatePrimeToggleLabel();
  renderAll();
});

$("#search").addEventListener("input", (e) => {
  state.query = e.target.value;
  renderAll();
});

$("#lang-toggle").addEventListener("click", () => {
  state.lang = state.lang === "ru" ? "en" : "ru";
  localStorage.setItem(LANG_KEY, state.lang);
  applyI18n();
  renderAll();
});

$("#refresh").addEventListener("click", async () => {
  await loadState();
  await loadWorldstate(true);
  renderAll();
});

listen("cache-changed", () => {
  setStatus(t("cache_changed"));
  loadState().then(renderAll);
});

// ---------- boot ----------

(async function boot() {
  applyI18n();
  wireSettings();
  renderAll();
  await loadState();
  renderAll();
  loadWorldstate();
  setInterval(() => {
    if (state.tab === "timers" && state.worldstate) renderTimers();
    renderBaroBanner();
  }, 1000);
  setInterval(() => loadWorldstate(true), 5 * 60 * 1000);
})();