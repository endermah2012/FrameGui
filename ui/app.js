// FrameGui UI logic. Talks to the Rust backend via Tauri invoke/event API.
// Supports Russian and English (toggle in Settings).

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
    tab_levels: "Уровни",
    badge_foundry: "В кузне",
    tab_assembly: "Собираемое",
    tab_junk: "Разное",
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
    junk_count: "предметов: {n}",
    sec_all: "Всё",
    sec_mods: "Моды",
    sec_consumables: "Расходники",
    sec_misc: "Ресурсы",
    sec_quests: "Квесты",
    sec_abilities: "Способности",
    mod_warframe: "Моды варфреймов",
    mod_weapon: "Моды оружия",
    mod_archwing: "Моды арчвингов",
    mod_sentinel: "Сентинелы и питомцы",
    mod_stance: "Стойки",
    mod_augment: "Аугменты",
    mod_magus: "Магус-арканы",
    mod_other: "Прочие улучшения",
    empty_mods: "Модов нет",
    empty_consumables: "Расходников нет",
    empty_misc: "Нет ресурсов",
    empty_abilities: "Нет открытых способностей",
    empty_equip: "Экипировка не найдена",
    empty_sets: "Нет собираемых предметов",
    badge_owned: "В инвентаре",
    badge_build: "Можно собрать",
    kind_warframe: "Варфреймы",
    kind_weapon: "Оружие",
    kind_sentinel: "Компаньоны",
    kind_other: "Прочее",
    grp_primary: "Основное оружие",
    grp_secondary: "Вторичное оружие",
    grp_melee: "Оружие ближнего боя",
    grp_weap_other: "Прочее оружие",
    grp_archwing: "Арчвинги",
    grp_archgun: "Оружие арчвинга",
    grp_archmelee: "Арчвинг ближнего боя",
    grp_zaw: "Зо",
    grp_kitgun: "Китганы",
    kind_amp: "Усилители",
    grp_necromech: "Некромехи",
    badge_have: "Есть",
    badge_nocraft: "Не крафтится",
    res_title: "Ресурсы для крафта",
    junk_spectres: "Призыв спектров",
    junk_upgrades: "Форма и катализаторы",
    junk_materials: "Самоцветы и руды (Деймос, Эйдолон)",
    junk_mechs: "Некромехи",
    junk_archwing: "Детали арчвингов",
    junk_pets: "Питомцы",
    junk_abilities: "Способности",
    junk_other: "Разное",
    junk_empty: "В Разном пусто",
    fiss_hard: "Сложный",
    note_nocraft: "Нет крафта: дроп, квест или магазин",
    sub_sentinels: "Стражи",
    sub_kubrow: "Кубрау",
    sub_kavats: "Каваты",
    sub_charger: "Гельминт-инфестоид",
    sub_moa: "МОА",
    sub_hound: "Гончая",
    sub_gear: "Снаряжение МОА и Гончей",
    sub_reviv: "Вульпафила и Придазит",
    sub_cores: "Ядра",
    sub_gyros: "Гироскопы",
    sub_brackets: "Кронштейны",
    sub_stabilizers: "Стабилизаторы",
    sub_mutagens: "Мутагены",
    sub_antigens: "Антигены",
    note_incub: "Выращивается в инкубаторе",
    note_khora: "Поставляется с варфреймом Кхора",
    note_baro: "Покупается у Баро Ки'Тир готовым",
    note_reviv: "Поймать в Камбион-Дрифте, ревивификация у Сона",
    note_sisters: "Дроп с Сестёр Парвос, сборка у Legs",
    note_legs: "Чертежи у Legs в Фортуне",
    baro_wares: "Товары Baro Ki'Teer",
    cyc_title: "Циклы планет",
    ev_title: "События",
    fiss_title: "Разломы",
    sortie_title: "Испытание",
    baro_title: "Baro Ki'Teer",
    baro_arrived: "Baro Ki'Teer прибыл!",
    baro_leaves: "убытие через {t}",
    baro_absent: "Baro Ki'Teer сейчас не в доке",
    baro_arrives: "прибудет через {t}",
    parts_count: "деталей {n}/{m}",
    m_rank: "Ранг {r}/{max}",
    sort_prio: "Приоритет",
    sort_name_asc: "Имя А→Я",
    sort_name_desc: "Имя Я→А",
    sort_parts_more: "Больше деталей",
    sort_parts_less: "Меньше деталей",
    tog_mastered: "Скрыть освоенные",
    tog_nocraft: "Скрыть без крафта",
    tog_zero: "Скрыть без деталей",
    m_left: "осталось {n} {u}",
    m_unit: "ОМ",
    m_mastered: "Освоено",
    m_forma: "Формы",
    m_past: "Освоено ранее — ранг {r}/{max}",
    timer_ends: "до конца {t}",
    d: "д", h: "ч", m: "м", s: "с",
    set_lang_title: "Язык интерфейса",
    lang_ru: "Русский",
    lang_en: "English",
    set_cache_title: "Путь к кэшу AlecaFrame",
    set_cache_path: "Папка с lastData.dat",
    set_cache_hint: "Оставь пустым для автоопределения. Сейчас читается:",
    set_keys_title: "Ключ и IV (обычно не нужны)",
    set_save: "Сохранить",
    set_reset: "Сбросить",
    set_market_title: "Warframe Market",
    set_market_hint: "Интеграция с ценами появится в одном из следующих обновлений. Токен будет храниться в Credential Manager Windows, а не в файле.",
    set_about_title: "О приложении",
    set_about_hint: "FrameGui читает локальный кэш AlecaFrame (только чтение) и данные таймеров с warframestat.us. К игровому процессу не обращается.",
  },
  en: {
    tab_inventory: "Inventory",
    tab_loadout: "Loadout",
    tab_levels: "Levels",
    badge_foundry: "In foundry",
    tab_assembly: "Assemblable",
    tab_junk: "Misc",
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
    junk_count: "items: {n}",
    sec_all: "All",
    sec_mods: "Mods",
    sec_consumables: "Consumables",
    sec_misc: "Resources",
    sec_quests: "Quests",
    sec_abilities: "Unlocks",
    mod_warframe: "Warframe Mods",
    mod_weapon: "Weapon Mods",
    mod_archwing: "Archwing Mods",
    mod_sentinel: "Sentinels & Pets",
    mod_stance: "Stances",
    mod_augment: "Augments",
    mod_magus: "Magus Arcanes",
    mod_other: "Other Upgrades",
    empty_mods: "No mods",
    empty_consumables: "No consumables",
    empty_misc: "No resources",
    empty_abilities: "No unlocks yet",
    empty_equip: "No equipment found",
    empty_sets: "Nothing to assemble",
    badge_owned: "In inventory",
    badge_build: "Can build",
    kind_warframe: "Warframes",
    kind_weapon: "Weapons",
    kind_sentinel: "Companions",
    kind_other: "Other",
    grp_primary: "Primary Weapons",
    grp_secondary: "Secondary Weapons",
    grp_melee: "Melee Weapons",
    grp_weap_other: "Other Weapons",
    grp_archwing: "Archwing",
    grp_archgun: "Arch-Guns",
    grp_archmelee: "Arch-Melee",
    grp_zaw: "Zaw",
    kind_amp: "Amps",
    grp_kitgun: "Kitguns",
    grp_necromech: "Necromechs",
    badge_have: "Owned",
    badge_nocraft: "Not craftable",
    res_title: "Craft resources",
    junk_spectres: "Spectre Summons",
    junk_upgrades: "Forma & Catalysts",
    junk_materials: "Gems & Ores (Deimos, Eidolon)",
    junk_mechs: "Necramechs",
    junk_archwing: "Archwing Parts",
    junk_pets: "Pets",
    junk_abilities: "Ability Overrides",
    junk_other: "Misc",
    junk_empty: "Misc is empty",
    fiss_hard: "Hard",
    note_nocraft: "No crafting — drops, quests or the store",
    sub_sentinels: "Sentinels",
    sub_kubrow: "Kubrow",
    sub_kavats: "Kavats",
    sub_charger: "Helminth Charger",
    sub_moa: "MOA",
    sub_hound: "Hound",
    sub_gear: "MOA & Hound Gear",
    sub_reviv: "Vulpaphyla & Predasite",
    sub_cores: "Cores",
    sub_gyros: "Gyros",
    sub_brackets: "Brackets",
    sub_stabilizers: "Stabilizers",
    sub_mutagens: "Mutagens",
    sub_antigens: "Antigens",
    note_incub: "Bred in an incubator",
    note_khora: "Comes with the Khora Warframe",
    note_baro: "Bought from Baro Ki'Teer (built)",
    note_reviv: "Catch in Cambion Drift, revivify at Son",
    note_sisters: "Drops from Sisters of Parvos, assembled at Legs",
    note_legs: "Blueprints from Legs in Fortuna",
    baro_wares: "Baro Ki'Teer's Wares",
    cyc_title: "Planet cycles",
    ev_title: "Events",
    fiss_title: "Fissures",
    sortie_title: "Sortie",
    baro_title: "Baro Ki'Teer",
    baro_arrived: "Baro Ki'Teer has arrived!",
    baro_leaves: "leaves in {t}",
    baro_absent: "Baro Ki'Teer is not in dock",
    baro_arrives: "arrives in {t}",
    parts_count: "{n}/{m} parts",
    m_rank: "Rank {r}/{max}",
    sort_prio: "Priority",
    sort_name_asc: "Name A→Z",
    sort_name_desc: "Name Z→A",
    sort_parts_more: "More parts",
    sort_parts_less: "Fewer parts",
    tog_mastered: "Hide mastered",
    tog_nocraft: "Hide non-craft",
    tog_zero: "Hide no parts",
    m_left: "{n} {u} left",
    m_unit: "MP",
    m_mastered: "Mastered",
    m_forma: "Forma",
    m_past: "Mastered before — rank {r}/{max}",
    timer_ends: "ends in {t}",
    d: "d", h: "h", m: "m", s: "s",
    set_lang_title: "Interface language",
    lang_ru: "Русский",
    lang_en: "English",
    set_cache_title: "AlecaFrame cache path",
    set_cache_path: "Folder with lastData.dat",
    set_cache_hint: "Leave empty for auto-detection. Currently reading:",
    set_keys_title: "Key & IV (usually not needed)",
    set_save: "Save",
    set_reset: "Reset",
    set_market_title: "Warframe Market",
    set_market_hint: "Pricing integration will arrive in one of the next updates. The token will be stored in Windows Credential Manager, not in a file.",
    set_about_title: "About",
    set_about_hint: "FrameGui reads AlecaFrame's local cache (read-only) and timer data from warframestat.us. It never touches the game process.",
  },
};

// Category labels. Keys match Rust's EQUIPMENT_CATEGORIES values.
const CATEGORY_RU = {
  "Warframes": "Варфреймы",
  "Primary Weapons": "Основное оружие",
  "Secondary Weapons": "Вторичное оружие",
  "Melee": "Оружие ближнего боя",
  "Sentinels": "Сентинелы и питомцы",
  "Archwing": "Арчвинги",
  "Operator Amps": "Усилители",
  "Robots": "Роботы",
};
const CATEGORY_ORDER = [
  "Warframes", "Primary Weapons", "Secondary Weapons", "Melee",
  "Sentinels", "Archwing", "Arch-Gun",
  "Operator Amps", "Robots",
];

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
    Wings: "Крылья", Core: "Ядро", Avionics: "Авионика", Fuselage: "Фюзеляж",
    Engines: "Двигатели",
  },
  en: {
    Blueprint: "Blueprint", Neuroptics: "Neuroptics", Chassis: "Chassis",
    Systems: "Systems", Helmet: "Helmet", Barrel: "Barrel", Receiver: "Receiver",
    Stock: "Stock", Blade: "Blade", Handle: "Handle", Link: "Link",
    Guard: "Guard", Hilt: "Hilt", Stars: "Stars", Grip: "Grip",
    UpperLimb: "Upper Limb", LowerLimb: "Lower Limb", WeaponGlove: "Weapon Glove",
    LeftGauntlet: "Left Gauntlet", RightGauntlet: "Right Gauntlet",
    Gauntlet: "Gauntlet", Glove: "Glove", Rivet: "Rivet", Carapace: "Carapace",
    Cerebrum: "Cerebrum", Beacon: "Beacon", Head: "Head", Engine: "Engine",
    Disc: "Disc", String: "String", Limb: "Limb",
    Wings: "Wings", Core: "Core", Avionics: "Avionics", Fuselage: "Fuselage",
    Engines: "Engines",
  },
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
  tab: "assembly",
  cat: "all",         // active category chip per tab
  primeOnly: false,
  query: "",
  sort: "prio",       // assembly sort preset
  togs: { mastered: false, nocraft: false, zero: false },
  lang: localStorage.getItem(LANG_KEY) || "ru",
  cacheInfo: null,
  meta: {},           // itemType -> { name, ru, pic }
};
{
  const st = loadSettings();
  state.sort = st.sort || "prio";
  state.togs = Object.assign(
    { mastered: false, nocraft: false, zero: false },
    st.togs);
}

// Persist the assembly sort preset and filter toggles.
function persistAssemblyPrefs() {
  saveSettings(Object.assign(loadSettings(), {
    sort: state.sort,
    togs: state.togs,
  }));
}

// ---------- helpers ----------

const $ = (sel) => document.querySelector(sel);

function fmt(n) { return Number(n ?? 0).toLocaleString(locale()); }

function fmtCompact(n) {
  try {
    return new Intl.NumberFormat(locale(), { notation: "compact", maximumFractionDigits: 1 }).format(Number(n ?? 0));
  } catch {
    return fmt(n);
  }
}

function prettyName(type) {
  if (!type) return "?";
  const segs = type.split("/").filter(Boolean);
  const last = segs[segs.length - 1] || type;
  return last
    .replace(/([a-z0-9])([A-Z])/g, "$1 $2")
    .replace(/([A-Z]+)([A-Z][a-z])/g, "$1 $2");
}

// ---------- item metadata (names + icons from AlecaFrame cachedData) ----------

// Direct raw.githubusercontent URLs. cdn.warframestat.us 301-redirects there,
// and hundreds of parallel redirects stall WebView2 image loads forever.
const CDN_IMG = "https://raw.githubusercontent.com/wfcd/warframe-items/master/data/img/";

// Canonical part images per slot class (user request): one image for all
// blueprints, per-class chassis/systems/helmet/neuroptics and weapon parts,
// with Prime variants — instead of every item requesting its own picture.
const CANON_PART_IMG = {
  Blueprint: ["blueprint.png", "blueprint.png"],
  Chassis: ["GenericWarframeChassis.png", "GenericWarframePrimeChassis.png"],
  Systems: ["GenericWarframeSystem.png", "GenericWarframePrimeSystem.png"],
  Helmet: ["GenericWarframeHelmet.png", "GenericWarframePrimeHelmet.png"],
  Neuroptics: ["GenericWarframeHelmet.png", "GenericWarframePrimeHelmet.png"],
  Barrel: ["GenericGunBarrel.png", "GenericGunPrimeBarrel.png"],
  Receiver: ["GenericGunReceiver.png", "GenericGunPrimeReceiver.png"],
  Stock: ["GenericGunStock.png", "GenericGunPrimeStock.png"],
  Blade: ["GenericWeaponBlade.png", "GenericWeaponPrimeBlade.png"],
  Hilt: ["GenericWeaponHilt.png", "GenericWeaponPrimeHilt.png"],
  Guard: ["GenericWeaponGuard.png", "GenericWeaponPrimeGuard.png"],
};
function canonPartIcon(token, prime, kind) {
  if (kind !== "warframe" && kind !== "weapon") return "";
  const m = CANON_PART_IMG[token];
  if (!m) return "";
  return `<img class="ico" loading="lazy" src="${CDN_IMG}${m[prime ? 1 : 0]}" alt="" `
    + `onerror="this.remove()" referrerpolicy="no-referrer">`;
}

function meta(type) { return state.meta[type] || null; }

/** Localized display name: RU name → EN name → camelCase fallback. */
function nameFor(type) {
  const m = meta(type);
  if (m) {
    if (state.lang === "ru" && m.ru) return m.ru;
    if (m.name) return m.name;
    if (m.ru) return m.ru;
  }
  return prettyName(type);
}

/** True if the item matches the search query in either language. */
function matchesQuery(type, q) {
  if (!q) return true;
  const m = meta(type);
  return norm(prettyName(type)).includes(q)
    || norm(m?.name).includes(q)
    || norm(m?.ru).includes(q);
}

/** Search a set by its localized name plus every part's name. */
function setNameMatches(s, q) {
  if (norm(s.name).includes(q)) return true;
  if (s.nameRu && norm(s.nameRu).includes(q)) return true;
  for (const p of s.parts || []) {
    if (p.itemType && matchesQuery(p.itemType, q)) return true;
  }
  for (const r of s.resources || []) {
    if (matchesQuery(r.itemType, q)) return true;
    if ((r.nameRu && norm(r.nameRu).includes(q)) || (r.name && norm(r.name).includes(q))) return true;
  }
  return false;
}

/** Lazy-loaded icon; on error (offline / unknown pic) collapses to nothing. */
function iconHtml(type) {
  const pic = meta(type)?.pic;
  if (!pic) return "";
  const url = CDN_IMG + encodeURIComponent(pic);
  return `<img class="ico" loading="lazy" src="${url}" alt="" `
    + `onerror="this.remove()" referrerpolicy="no-referrer">`;
}

/** warframe-items has no per-part art — slots fall back to generic icons. */
const GENERIC_PART = {
  Barrel: ["Gun", "Barrel"],
  Receiver: ["Gun", "Receiver"],
  Stock: ["Gun", "Stock"],
  Blade: ["Weapon", "Blade"],
  Handle: ["Weapon", "Hilt"],
  Chassis: ["Warframe", "Chassis"],
  Helmet: ["Warframe", "Helmet"],
  Systems: ["Warframe", "System"],
  Harness: ["Archwing", "Harness"],
  Wings: ["Archwing", "Wings"],
};

function genericPartIcon(s, p) {
  if (p.token === "Blueprint" || p.token === "Neuroptics") return "";
  let g = GENERIC_PART[p.token];
  if (s.kind === "archwing" && (p.token === "Systems" || p.token === "Wings" || p.token === "Harness")) {
    g = ["Archwing", p.token];
  }
  if (!g) return "";
  const file = `Generic${g[0]}${s.prime ? "Prime" : ""}${g[1]}.png`;
  return `<img class="ico" loading="lazy" src="${CDN_IMG}${file}" alt="" `
    + `onerror="this.remove()" referrerpolicy="no-referrer">`;
}

async function loadItemMeta() {
  const g = state.game;
  if (!g) return;
  const types = new Set();
  const add = (t) => { if (t) types.add(t); };
  for (const s of g.inventory?.mods || []) add(s.itemType);
  for (const s of g.inventory?.consumables || []) add(s.itemType);
  for (const s of g.inventory?.abilities || []) add(s.itemType);
  for (const s of g.inventory?.misc || []) add(s.itemType);
  for (const x of g.inventory?.quests || []) add(x.itemType);
  for (const e of g.inventory?.equipment || []) add(e.itemType);
  for (const set of g.assembly?.sets || []) {
    for (const p of set.parts || []) add(p.itemType);
  }
  try {
    state.meta = await invoke("get_item_meta", { types: [...types] });
  } catch (e) {
    console.warn("item meta unavailable:", e);
    state.meta = {};
  }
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

function setStatus(text, isError) {
  const el = $("#status");
  el.textContent = text;
  el.classList.toggle("error", !!isError);
}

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
    await loadItemMeta();
    try {
      const info = await invoke("cache_info", { cachePath: s.cachePath || null });
      state.cacheInfo = info;
      const dir = info.path.replace(/[\\/][^\\/]*$/, "");
      invoke("watch_dir", { dir });
      const nowEl = $("#set-cache-now");
      if (nowEl) nowEl.textContent = info.path || "—";
      const mtime = info.modified ? new Date(info.modified * 1000).toLocaleString(locale()) : "—";
      const sizeKb = info.bytes ? Math.round(info.bytes / 1024).toLocaleString(locale()) : "—";
      $("#cache-info").textContent = `${info.path || "—"} · ${sizeKb} KB · ${mtime}`;
    } catch { /* non-critical */ }
  } catch (e) {
    setStatus(`${t("error_short")}: ${String(e)}`, true);
    return;
  }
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
  const active = trader && (!trader.activation || new Date(trader.activation).getTime() <= Date.now());
  if (!active) { el.hidden = true; return; }
  const eta = trader.expiry ? countdown(trader.expiry) : null;
  el.hidden = false;
  el.innerHTML = `◈ ${esc(t("baro_arrived"))} · ${esc(relayLabel(trader.location))}` +
    (eta ? ` — ${esc(t("baro_leaves", { t: eta.text }))}` : "");
}

// ---------- shared UI pieces ----------

function chipsHtml(items, active) {
  return `<div class="chips">` + items
    .map((it) => `<button class="chip ${it.key === active ? "on" : ""}" data-cat="${esc(it.key)}">${esc(it.label)}</button>`)
    .join("") + `</div>`;
}

function wireChips(page) {
  page.querySelectorAll("[data-cat]").forEach((b) =>
    b.addEventListener("click", () => { state.cat = b.dataset.cat; renderAll(); }));
}

// Accordion behaviour: opening a section closes the other sections of the
// same page, so the list never grows into one long scroll.
document.addEventListener("toggle", (e) => {
  const d = e.target;
  if (!d.open || !d.classList?.contains("sect")) return;
  d.parentElement?.querySelectorAll("details.sect[open]").forEach((o) => {
    if (o !== d) o.open = false;
  });
}, true);

function sectionHtml(key, title, count, bodyHtml, open = false) {
  // Collapsed by default; open when a filter chip selects a single category.
  // The browser keeps the user's open/close state while they stay on the tab.
  return `<details class="sect" data-sect="${esc(key)}"${open ? " open" : ""}>
    <summary>${esc(title)}${count != null ? ` <span class="cnt">${count}</span>` : ""}</summary>
    <div class="sect-body">${bodyHtml}</div></details>`;
}

/** Localized name of an assembled set (RU name when available). */
function setLabel(s) {
  if (state.lang === "ru" && s.nameRu) return s.nameRu;
  return s.name;
}

/** Icon of the finished set item: set icon, else the first known part's icon. */
function setIconHtml(s) {
  if (s.pic) {
    return `<img class="ico set-ico" loading="lazy" src="${CDN_IMG}${encodeURIComponent(s.pic)}" `
      + `alt="" onerror="this.remove()" referrerpolicy="no-referrer">`;
  }
  for (const p of s.parts || []) {
    if (p.itemType && meta(p.itemType)?.pic) return iconHtml(p.itemType);
  }
  return "";
}

// ---------- renderers ----------

function renderInventory() {
  const inv = state.game?.inventory;
  const page = $("#tab-inventory");
  if (!inv) { page.innerHTML = `<div class="empty">${esc(t("cache_not_loaded"))}</div>`; return; }

  const q = norm(state.query);
  let shown = 0;

  const stackBody = (stacks) => {
    const list = (stacks || []).filter((s) => matchesQuery(s.itemType, q));
    shown += list.length;
    if (!list.length) return `<div class="empty small">${esc(t("nothing_found"))}</div>`;
    return `<div class="grid">` + list
      .map((s) => `<div class="item">${iconHtml(s.itemType)}<span class="name" title="${esc(s.itemType)}">${esc(nameFor(s.itemType))}</span>
        <span class="count">${fmt(s.itemCount)}</span></div>`)
      .join("") + `</div>`;
  };

  // The RawUpgrades array mixes warframe/weapon mods, stances, augments,
  // sentinel & pet precepts and magus arcanes — split them by path.
  const modGroups = [
    { key: "mod_warframe", label: t("mod_warframe"), test: (ty) => /\/mods\/(warframe|sets|aura)\//i.test(ty) },
    { key: "mod_weapon", label: t("mod_weapon"), test: (ty) => /\/mods\/(rifle|pistol|shotgun|melee)\//i.test(ty) || /dualsource/i.test(ty) },
    { key: "mod_archwing", label: t("mod_archwing"), test: (ty) => /\/mods\/archwing\//i.test(ty) },
    { key: "mod_sentinel", label: t("mod_sentinel"), test: (ty) => /\/mods\/sentinel\//i.test(ty) || /sentinelprecepts|petprecepts|\/friendly\/pets\//i.test(ty) },
    { key: "mod_stance", label: t("mod_stance"), test: (ty) => /meleetre/i.test(ty) },
    { key: "mod_augment", label: t("mod_augment"), test: (ty) => /augmentcard/i.test(ty) },
    { key: "mod_magus", label: t("mod_magus"), test: (ty) => /\/cosmeticenhancers\//i.test(ty) },
    { key: "mod_other", label: t("mod_other"), test: () => true },
  ];
  const defs = [];
  for (const g of modGroups) {
    const list = (inv.mods || []).filter((s) => g.test(s.itemType));
    if (!list.length) continue;
    defs.push([g.key, g.label, stackBody(list), t("empty_mods")]);
  }
  defs.push(["consumables", t("sec_consumables"), stackBody(inv.consumables), t("empty_consumables")]);
  defs.push(["misc", t("sec_misc"), stackBody(inv.misc), t("empty_misc")]);

  const quests = (inv.quests || []).filter((x) => matchesQuery(x.itemType, q));
  defs.push(["quests", t("sec_quests"),
    `<div class="grid">` + quests
      .map((x) => `<div class="item">${iconHtml(x.itemType)}<span class="name">${esc(nameFor(x.itemType))}</span>
        <span class="count ${x.completed ? "ok" : ""}">${x.completed ? "✓" : "…"}</span></div>`)
      .join("") + `</div>`,
    ""]);

  // One-time unlocks (summons, auto-hack, air support…) — next to quests.
  defs.push(["abilities", t("sec_abilities"), stackBody(inv.abilities), t("empty_abilities")]);

  const visible = defs.filter((d) => state.cat === "all" || state.cat === d[0]);
  const chips = [{ key: "all", label: t("sec_all") }]
    .concat(defs.filter((d) => d[2].includes("grid")).map((d) => ({ key: d[0], label: d[1] })));

  let html = chipsHtml(chips, state.cat);
  html += visible
    .map((d) => sectionHtml(d[0], d[1], null, d[2] || `<div class="empty small">${esc(d[3])}</div>`, state.cat !== "all"))
    .join("");

  page.innerHTML = html;
  wireChips(page);
  $("#counter").textContent = q ? t("found", { n: shown }) : "";
}

// ---------- mastery points ----------
// The cache stores no mastery totals, so they are derived from each item's XP
// using the official affinity curves: reaching rank n costs 500·n² for weapons
// and 1000·n² for warframes/companions. Every rank grants 100 mastery points
// (weapons & co.) or 200 (warframes, companions, necramechs). Rank caps:
// 30 normally, 40 for over-levelled weapons (Tenno/Kuva/Tenet/Coda/Paracesis)
// and necramechs (separate XP tables for ranks 31–40).
const OVERLEVEL_WEAPON = [930500, 962000, 1506500, 1540000, 2152500, 2188000, 2872500, 2910000, 3670500, 3710000];
const OVERLEVEL_NECH = [1861000, 1924000, 3013000, 3080000, 4305000, 4376000, 5745000, 5820000, 7341000, 7420000];
const FRAME_LIKE = new Set(["Warframes", "Sentinels", "Pets", "Robots"]);

/** Over-level XP table for Kuva / Tenet / Coda / Paracesis weapons, if any.
 *  Internal type names lie (Tenet Diplos is `CrpBriefcaseAkimboPistol`,
 *  Coda Bassocyst is `1999InfShotgunWeapon`), so the localized display name
 *  is checked first and only the LAST path segment as a fallback. */
function overLevelTable(itemType, frame) {
  if (frame) return null;
  const m = meta(itemType);
  const last = (itemType || "").split("/").pop() || "";
  const hit = /\b(kuva|tenet|coda|paracesis)\b/i.test(m?.name || "")
    || /Kuva|Tenet|Coda|Paracesis/.test(last);
  return hit ? OVERLEVEL_WEAPON : null;
}

function masteryInfo(itemType, category, xp, formas, max40) {
  const ty = norm(itemType);
  const necro = category === "Robots" || ty.includes("mechsuit") || ty.includes("necramech");
  const frame = FRAME_LIKE.has(category) ||
    (category === "Archwing" && (ty.includes("spacesuit") || ty.includes("/archwingsuits")
      || ty.includes("jetpack") || ty.includes("/powersuits/archwing/")));
  const points = frame ? 200 : 100;
  const curve = frame ? 1000 : 500;
  const over = necro ? OVERLEVEL_NECH : overLevelTable(itemType, frame);
  const cap = over ? 40 : frame ? 30 : max40 ? 30 + 2 * Math.min(formas || 0, 5) : 30;
  const cum = (n) => (over && n > 30 ? over[n - 31] : curve * n * n);
  let rank = 0;
  for (let n = 1; n <= cap; n++) {
    if ((xp ?? 0) >= cum(n)) rank = n;
    else break;
  }
  const total = cap * points;
  const earned = rank * points;
  return { rank, cap, earned, total, left: total - earned, maxed: rank >= cap };
}

function renderLoadout() {
  const inv = state.game?.inventory;
  const page = $("#tab-loadout");
  if (!inv) { page.innerHTML = `<div class="empty">${esc(t("cache_not_loaded"))}</div>`; return; }
  const q = norm(state.query);

  // Aggregate duplicates: same item type counted once with ×N.
  const agg = new Map(); // key -> { category, itemType, xp, count }
  for (const it of inv.equipment || []) {
    const k = `${it.category}|${it.itemType}`;
    const e = agg.get(k);
    if (e) { e.count++; e.xp = Math.max(e.xp, it.xp); }
    else agg.set(k, { category: it.category, itemType: it.itemType, xp: it.xp ?? 0, count: 1 });
  }

  const byCategory = {};
  for (const e of agg.values()) (byCategory[e.category] ||= []).push(e);

  const present = [...CATEGORY_ORDER.filter((c) => byCategory[c]),
    ...Object.keys(byCategory).filter((c) => !CATEGORY_ORDER.includes(c))];
  const chips = [{ key: "all", label: t("sec_all") }]
    .concat(present.map((c) => ({ key: c, label: categoryLabel(c) })));

  let shown = 0;
  let html = chipsHtml(chips, state.cat);

  for (const cat of present) {
    if (state.cat !== "all" && state.cat !== cat) continue;
    const items = (byCategory[cat] || []).filter(
      (it) => (!state.primeOnly || isPrime(it.itemType)) && matchesQuery(it.itemType, q)
    );
    if (!items.length) continue;
    shown += items.reduce((a, it) => a + it.count, 0);
    const cards = items
      .map((it) => {
        const mi = masteryInfo(it.itemType, it.category, it.xp);
        const right = mi.maxed
          ? "✓"
          : `${fmt(mi.left)} ${t("m_unit")}`;
        const tip = `${t("m_rank", { r: mi.rank, max: mi.cap })} · ${t("m_left", { n: fmt(mi.left), u: t("m_unit") })}`;
        return `<div class="item eq ${isPrime(it.itemType) ? "prime" : ""}">
        ${iconHtml(it.itemType)}<span class="name" title="${esc(it.itemType)}">${esc(nameFor(it.itemType))}
        ${it.count > 1 ? `<span class="mult">×${it.count}</span>` : ""}</span>
        <span class="mastery ${mi.maxed ? "maxed" : ""}" title="${esc(tip)}">${esc(t("m_rank", { r: mi.rank, max: mi.cap }))} · ${esc(right)}</span></div>`;
      })
      .join("");
    html += sectionHtml(cat, categoryLabel(cat), items.length, `<div class="grid">${cards}</div>`, state.cat !== "all");
  }

  if (!html.includes("sect-body") || shown === 0) {
    html += `<div class="empty">${esc(q || state.primeOnly ? t("nothing_found") : t("empty_equip"))}</div>`;
  }
  page.innerHTML = html;
  wireChips(page);
  $("#counter").textContent = shown ? t("shown", { n: shown }) : "";
}

// A slot counts as done only when the recipe need is met — dual wield
// sets ask for two copies of the same part.
const partOk = (p) => p.state === "owned" && (p.need || 1) <= (p.count || 0);
const ownedParts = (s) => (s.parts || []).filter(partOk).length;
const bpParts = (s) => (s.parts || []).filter((p) => p.state === "blueprint").length;

// CSS class per slot state (missing / blueprint-only / owned).
const stateClass = { owned: "p-owned", blueprint: "p-bp", missing: "p-missing" };

// Backpack icon for the «in inventory» badge (compact, no words).
const BAG_SVG = '<svg viewBox="0 0 24 24" width="11" height="11" fill="currentColor" aria-hidden="true"><path d="M10 2h4a3 3 0 0 1 3 3v1h1a3 3 0 0 1 3 3v10a3 3 0 0 1-3 3H6a3 3 0 0 1-3-3V9a3 3 0 0 1 3-3h1V5a3 3 0 0 1 3-3zm0 4h4V5a1 1 0 0 0-1-1h-2a1 1 0 0 0-1 1v1z"/></svg>';

// Priority layers (user-defined):
//  0 owned (in inventory) — top;
//  1 craftable from physical parts (blueprint + parts + forma/cells);
//  2 craftable from blueprint + resources only — lower;
//  3 no crafting at all (drops / shops);
//  4 mastered but gone from inventory — very bottom.
function rankOf(s) {
  if (s.owned) return 0;
  if (s.masteredXp != null) return 4;
  if (s.craftable === false) return 3;
  const phys = (s.parts || []).some((p) => p.token !== "Blueprint");
  return phys ? 1 : 2;
}
function rankSort(a, b) {
  return rankOf(a) - rankOf(b) ||
    ownedParts(b) - ownedParts(a) ||
    bpParts(b) - bpParts(a) ||
    norm(setLabel(a)).localeCompare(norm(setLabel(b)));
}
// Active sort preset for the assembly tab.
function sortFn() {
  switch (state.sort) {
    case "name-asc":
      return (a, b) => norm(setLabel(a)).localeCompare(norm(setLabel(b)));
    case "name-desc":
      return (a, b) => norm(setLabel(b)).localeCompare(norm(setLabel(a)));
    case "parts-more":
      return (a, b) => ownedParts(b) - ownedParts(a) || rankSort(a, b);
    case "parts-less":
      return (a, b) => ownedParts(a) - ownedParts(b) || rankSort(a, b);
    default:
      return rankSort;
  }
}
// Sort preset select + filter toggles above the section list.
function sortBarHtml() {
  const opts = [
    ["prio", "sort_prio"],
    ["name-asc", "sort_name_asc"],
    ["name-desc", "sort_name_desc"],
    ["parts-more", "sort_parts_more"],
    ["parts-less", "sort_parts_less"],
  ].map(([v, k]) =>
    `<option value="${v}"${state.sort === v ? " selected" : ""}>${esc(t(k))}</option>`
  ).join("");
  const tog = (k, label) =>
    `<button class="chip tog ${state.togs[k] ? "on" : ""}" data-tog="${k}">${esc(t(label))}</button>`;
  return `<div class="sortbar"><select data-sort aria-label="sort">${opts}</select>`
    + tog("mastered", "tog_mastered")
    + tog("nocraft", "tog_nocraft")
    + tog("zero", "tog_zero")
    + `</div>`;
}

// Companion family from the localized name — drives the companion sub-tabs
// (suits are tracked simply, gear and revivification components by craft).
function petGroup(s) {
  // Display names may have the species stripped; the stem keeps it.
  const n = `${s.nameRu || s.name || ""} ${s.stem || ""}`;
  const ty = (s.parts[0] && s.parts[0].itemType) || (s.resources[0] && s.resources[0].itemType) || "";
  if (s.kind === "sentinel") return "sentinels";
  if (/кубрау|kubrow/i.test(n)) return "kubrow";
  if (/кават|kavat|венари|venari/i.test(n)) return "kavats";
  if (/инфестоид|charger/i.test(n)) return "charger";
  if (/гончая|hound/i.test(n) || /Zanuka/.test(ty)) return "hound";
  if (/мутаген|антиген|mutagen|antigen/i.test(n)) return "reviv";
  if (/вульпафила|придазит|vulpaphyla|predasite/i.test(n)) return "reviv";
  return "moa";
}
// Which modular part class a companion gear card belongs to.
function petPartClass(s) {
  const n = (s.nameRu || s.name || "").toLowerCase();
  if (/ядро|core/.test(n)) return "cores";
  if (/гироскоп|gyro/.test(n)) return "gyros";
  if (/лапк|кронштейн|bracket/.test(n)) return "brackets";
  if (/стабилизатор|stabiliz/.test(n)) return "stabilizers";
  return "models";
}

// Modular weapon component class from the game path (Tip/Handle/Balance for
// Zaw, Barrels/Handles/Clips for kitguns) — drives the nested sub-sections.
function modularSub(s) {
  const ty = (s.parts[0] && s.parts[0].itemType) || "";
  let m = ty.match(/ModularMelee01\/([A-Za-z]+)\//);
  if (m) return m[1];
  m = ty.match(/InfKitGun\/([A-Za-z]+)\//);
  if (m) return m[1];
  m = ty.match(/OperatorAmplifiers\/(?:Set\d+\/)?(Barrel|Chassis|Grip)\//);
  if (m) return m[1] === "Barrel" ? "Prisms" : m[1] === "Chassis" ? "Scaffolds" : "Braces";
  m = ty.match(/OperatorAmplifiers\/SentTrainingAmplifier\/SentAmpTraining(Barrel|Chassis|Grip)$/);
  if (m) return m[1] === "Barrel" ? "Prisms" : m[1] === "Chassis" ? "Scaffolds" : "Braces";
  // Training amp parts have no class segment in the path — fall back to names.
  const nm = `${s.nameRu || ""} ${s.name || ""}`;
  if (/prism|призм/i.test(nm)) return "Prisms";
  if (/scaffold|каркас/i.test(nm)) return "Scaffolds";
  if (/brace|рукоять/i.test(nm)) return "Braces";
  m = ty.match(/SUModular(?:Primary|Secondary)Set1\/(Barrels?|Handles?|Clips?)\//);
  // Normalise singular path segments (Barrel/Handle/Clip) to the plural
  // group names used by the Infested set, so both vendors share sub-tabs.
  return m ? (m[1].endsWith("s") ? m[1] : m[1] + "s") : "";
}
// Pets incubated in the breeding pen (kubrow, kavat, helminth charger) are
// «crafted» from gathered resources — no «not craftable» tag for them.
const HIDE_NOCRAFT_TAGS = new Set(["kubrow", "kavats", "charger"]);

// Fallback label for slots whose token has no translation: split camelCase.
function humanize(tok) {
  return tok.replace(/([a-z0-9])([A-Z])/g, "$1 $2");
}

const SUB_LABEL = {
  ru: { Tip: "Наконечники", Handle: "Рукояти", Balance: "Балансиры", Barrels: "Стволы", Clips: "Магазины", Handles: "Рукояти",
    Prisms: "Призмы", Scaffolds: "Каркасы", Braces: "Рукояти" },
  en: { Tip: "Tips", Handle: "Handles", Balance: "Balancers", Barrels: "Barrels", Clips: "Clips", Handles: "Handles",
    Prisms: "Prisms", Scaffolds: "Scaffolds", Braces: "Braces" },
};

function setCardHtml(s, noteKey, hideBadge) {
        // "Prime" is already part of the name — no separate badge.
        // Owned sets also show whether the item itself is mastered.
        let masteryBadge = "";
        let rankBadge = "";
        if (s.owned && s.ownedItemType) {
          const cat = s.kind === "warframe" ? "Warframes" : s.kind === "sentinel" ? "Sentinels" : s.kind === "pet" ? "Pets"
            : s.kind === "robot" ? "Robots" : s.kind === "archwing" ? "Archwing" : "";
          // Only Kuva/Coda/Dogmat weapons gain +2 max rank per Forma.
          const max40 = /kuva|coda|dogmat/i.test(`${s.name} ${s.stem}`);
          if (s.xp == null) {
            // No XP row in the cache: the item is still in the foundry.
            masteryBadge = `<span class="badge" title="${esc(t("badge_foundry"))}">${esc(t("badge_foundry"))}</span>`;
          } else {
            const mi = masteryInfo(s.ownedItemType, cat, s.xp, s.formas, max40);
            // Historically mastered items stay mastered even after a Forma
            // reset dropped the stored XP back to zero.
            const miPast = (s.masteredXp ?? 0) > 0
              ? masteryInfo(s.ownedItemType, cat, s.masteredXp, s.formas, max40)
              : mi;
            if (mi.maxed || miPast.maxed) {
              masteryBadge = `<span class="badge ok" title="${esc(t("m_mastered"))}">✓</span>`;
            }
            // The rank stays visible; a maxed item shows just the number.
            rankBadge = `<span class="badge mastery-b" title="${esc(t("m_rank", { r: mi.rank, max: mi.cap }))} · ${esc(t("m_left", { n: fmt(mi.left), u: t("m_unit") }))}">${mi.maxed ? mi.rank : `${mi.rank}/${mi.cap}`}</span>`;
          }
        } else if (!s.owned && s.masteredXp != null) {
          // Crafted and levelled in the past, gone from inventory now.
          const max40 = /kuva|coda|dogmat/i.test(s.name);
          const mi = masteryInfo(
            s.name,
            s.kind === "warframe" ? "Warframes" : s.kind === "sentinel" ? "Sentinels" : s.kind === "robot" ? "Robots" : "",
            s.masteredXp, s.formas, max40);
          masteryBadge = mi.maxed
            ? `<span class="badge ok" title="${esc(t("m_mastered"))}">✓</span>`
            : `<span class="badge mastery-b" title="${esc(t("m_past", { r: mi.rank, max: mi.cap }))}">${mi.rank}/${mi.cap}</span>`;
        }
        const badges = [
          s.owned ? `<span class="badge ok" title="${esc(t("badge_owned"))}">${BAG_SVG}</span>` : "",
          s.formas ? `<span class="badge" title="${esc(t("m_forma"))}">⬡${s.formas}</span>` : "",
          masteryBadge,
          rankBadge,
          s.can_build ? `<span class="badge build">${esc(t("badge_build"))}</span>` : "",
          !s.owned && s.craftable === false && !hideBadge
            ? `<span class="badge nocraft">${esc(t("badge_nocraft"))}</span>`
            : "",
          !s.owned && s.parts?.length
            ? `<span class="badge" title="${esc(t("parts_count", { n: ownedParts(s), m: s.parts.length }))}">${ownedParts(s)}/${s.parts.length}</span>`
            : "",
        ].join("");
        const parts = s.parts
          .map((p) => {
            const ok = partOk(p);
            const need = p.need || 1;
            const count = need > 1
              ? `<span class="qty">×${need}</span>`
              : ok && p.count > 1 ? `<span class="qty">×${fmt(p.count)}</span>` : "";
            const mark = ok ? "✓" : p.state === "owned" ? "◐" : p.state === "blueprint" ? "◻" : "·";
            let label = partLabel(p.token) || (p.itemType ? nameFor(p.itemType) : "");
            if (/blueprint$/i.test(label)) label = partLabel("Blueprint");
            if (!label) label = humanize(p.token);
            const ico = canonPartIcon(p.token, s.prime, s.kind)
              || iconHtml(p.itemType)
              || genericPartIcon(s, p);
            return `<li class="${ok ? "p-owned" : p.state === "owned" ? "p-bp" : stateClass[p.state]}" title="${esc(p.itemType || "")}"><span class="pm">${mark}</span>${ico}<span class="txt">${esc(label)}</span>${count}</li>`;
          })
          .join("");
        const res = (s.resources || []).length
          ? `<div class="res"><div class="res-t">${esc(t("res_title"))}</div><ul class="parts">${s.resources
              .map((r) => {
                let rl = state.lang === "ru" && r.nameRu ? r.nameRu : (r.name || r.itemType);
                if (/blueprint$/i.test(rl) || /blueprint$/i.test(r.itemType || "")) {
                  rl = partLabel("Blueprint");
                }
                return `<li title="${esc(r.itemType)}">${picHtml(r.pic)}<span class="txt">${esc(rl)}</span><span class="qty">×${fmt(r.count)}</span></li>`;
              })
              .join("")}</ul></div>`
          : "";
        const note = noteKey
          ? `<div class="note">${esc(t(noteKey))}</div>`
          : s.craftable === false
            ? `<div class="note">${esc(t("note_nocraft"))}</div>`
            : "";
        return `<div class="card set ${s.owned ? "is-owned" : ""} ${s.can_build ? "is-buildable" : ""}">
          <h3>${setIconHtml(s)}<span class="set-name">${esc(setLabel(s))}</span> ${badges}</h3>
          ${parts ? `<ul class="parts">${parts}</ul>` : ""}${res}${note}</div>`;
}

function subsHtml(subs) {
  return subs.map(([seg, list]) => {
    const label = (SUB_LABEL[state.lang] && SUB_LABEL[state.lang][seg]) || seg;
    return `<details class="sect sub"><summary>${esc(label)} <span class="cnt">${list.length}</span></summary>`
      + `<div class="grid cards-grid">${list.map((s) => setCardHtml(s)).join("")}</div></details>`;
  }).join("");
}

function renderAssembly() {
  const asm = state.game?.assembly;
  const page = $("#tab-assembly");
  if (!asm) { page.innerHTML = `<div class="empty">${esc(t("cache_not_loaded"))}</div>`; return; }
  const q = norm(state.query);
  let shown = 0;

  // Sections: Warframes, then weapons split by class, then companions, then
  // leftovers. Weapons without a resolvable class fall into "other weapons".
  const groups = [
    { key: "warframe", label: t("kind_warframe"), test: (s) => s.kind === "warframe" },
    { key: "primary", label: t("grp_primary"), test: (s) => s.kind === "weapon" && s.weaponClass === "primary" },
    { key: "secondary", label: t("grp_secondary"), test: (s) => s.kind === "weapon" && s.weaponClass === "secondary" },
    { key: "melee", label: t("grp_melee"), test: (s) => s.kind === "weapon" && s.weaponClass === "melee" },
    { key: "archwing", label: t("grp_archwing"), test: (s) => s.kind === "archwing" },
    { key: "archgun", label: t("grp_archgun"), test: (s) => s.kind === "weapon" && s.weaponClass === "archgun" },
    { key: "archmelee", label: t("grp_archmelee"), test: (s) => s.kind === "weapon" && s.weaponClass === "archmelee" },
    { key: "zaw", label: t("grp_zaw"), test: (s) => s.kind === "zaw" },
    { key: "kitgun", label: t("grp_kitgun"), test: (s) => s.kind === "kitgun" },
    { key: "amp", label: t("kind_amp"), test: (s) => s.kind === "amp" },
    { key: "robot", label: t("grp_necromech"), test: (s) => s.kind === "robot" },
    { key: "sentinel", label: t("kind_sentinel"), test: (s) => s.kind === "sentinel" || s.kind === "pet" },
    { key: "other", label: t("kind_other"), test: (s) => s.kind === "other" || (s.kind === "weapon" && !s.weaponClass) },
  ];
  const chips = [{ key: "all", label: t("sec_all") }]
    .concat(groups.map((g) => ({ key: g.key, label: g.label })));

  let html = chipsHtml(chips, state.cat) + sortBarHtml();

  const sorter = sortFn();
  for (const g of groups) {
    if (state.cat !== "all" && state.cat !== g.key) continue;
    const sets = asm.sets
      .filter(g.test)
      .filter((s) => !state.primeOnly || s.prime)
      .filter((s) => !q || setNameMatches(s, q))
      .filter((s) => !state.togs.mastered || s.masteredXp == null)
      .filter((s) => !state.togs.nocraft || s.craftable !== false)
      .filter((s) => !state.togs.zero || ownedParts(s) > 0);
    if (!sets.length) continue;
    sets.sort(sorter);
    shown += sets.length;

    // Zaw / kitguns: the progress-defining parts stay on the main grid, the
    // rest move into collapsible sub-sections (hidden while collapsed).
    if (g.key === "sentinel") {
      // Companions split into collapsible sub-tabs by family.
      const groups = [
        ["sentinels", "sub_sentinels", ""],
        ["kubrow", "sub_kubrow", "note_incub"],
        ["kavats", "sub_kavats", "note_incub"],
        ["charger", "sub_charger", "note_incub"],
        ["moa", "sub_moa", "note_legs"],
        ["hound", "sub_hound", "note_sisters"],
        ["reviv", "sub_reviv", "note_reviv"],
      ];
      const PART_I18N = {
        cores: "sub_cores",
        gyros: "sub_gyros",
        brackets: "sub_brackets",
        stabilizers: "sub_stabilizers",
      };
      let body = "";
      for (const [key, labelKey, noteKey] of groups) {
        const list = sets.filter((s) => petGroup(s) === key);
        if (!list.length) continue;
        list.sort(sorter);
        let inner = "";
        if (key === "moa" || key === "hound") {
          // Models on the main grid, every other part class in its own
          // collapsible sub-sub-tab.
          const byPart = new Map();
          for (const s of list) {
            const c = petPartClass(s);
            if (!byPart.has(c)) byPart.set(c, []);
            byPart.get(c).push(s);
          }
          const models = byPart.get("models") || [];
          inner = `<div class="grid cards-grid">${models.map((s) => setCardHtml(s, noteKey)).join("")}</div>`;
          for (const c of ["cores", "gyros", "brackets", "stabilizers"]) {
            const l2 = byPart.get(c);
            if (!l2 || !l2.length) continue;
            inner += `<details class="sect sub"><summary>${esc(t(PART_I18N[c]))} <span class="cnt">${l2.length}</span></summary>`
              + `<div class="grid cards-grid">${l2.map((s) => setCardHtml(s, noteKey)).join("")}</div></details>`;
          }
        } else if (key === "reviv") {
          // Subspecies pets on the main grid (revivification is their
          // "craft"), mutagens and antigens in sub-sub-tabs.
          const nm = (s) => s.nameRu || s.name || "";
          const pets = list.filter((s) => !/мутаген|антиген|mutagen|antigen/i.test(nm(s)));
          const muts = list.filter((s) => /мутаген|mutagen/i.test(nm(s)));
          const ants = list.filter((s) => /антиген|antigen/i.test(nm(s)));
          inner = `<div class="grid cards-grid">${pets.map((s) => setCardHtml(s, noteKey, true)).join("")}</div>`;
          for (const [lbl, l2] of [["sub_mutagens", muts], ["sub_antigens", ants]]) {
            if (!l2.length) continue;
            inner += `<details class="sect sub"><summary>${esc(t(lbl))} <span class="cnt">${l2.length}</span></summary>`
              + `<div class="grid cards-grid">${l2.map((s) => setCardHtml(s, "")).join("")}</div></details>`;
          }
        } else {
          inner = `<div class="grid cards-grid">${list
            .map((s) => {
              let nk = noteKey;
              if (key === "kavats" && /венари|venari/i.test(s.nameRu || s.name || "")) nk = "note_khora";
              if (key === "sentinels" && /prisma|призма/i.test(s.nameRu || s.name || "")) nk = "note_baro";
              return setCardHtml(s, nk, HIDE_NOCRAFT_TAGS.has(key));
            })
            .join("")}</div>`;
        }
        body += `<details class="sect sub"><summary>${esc(t(labelKey))} <span class="cnt">${list.length}</span></summary>${inner}</details>`;
      }
      html += sectionHtml(g.key, g.label, sets.length, body, state.cat !== "all");
      continue;
    }

    let mainSets = sets;
    const subs = [];
    if (g.key === "zaw" || g.key === "kitgun" || g.key === "amp") {
      const mainSeg = g.key === "zaw" ? "Tip" : g.key === "amp" ? "Prisms" : "Barrels";
      mainSets = sets.filter((s) => {
        const seg = modularSub(s);
        return seg === mainSeg || seg === "";
      });
      const bySub = new Map();
      for (const s of sets) {
        const seg = modularSub(s);
        if (seg && seg !== mainSeg) {
          if (!bySub.has(seg)) bySub.set(seg, []);
          bySub.get(seg).push(s);
        }
      }
      for (const [seg, list] of bySub) {
        list.sort(sorter);
        subs.push([seg, list]);
      }
    }

    const cards = mainSets
      .map((s) => setCardHtml(s))
      .join("");
    html += sectionHtml(g.key, g.label, sets.length, `<div class="grid cards-grid">${cards}</div>` + subsHtml(subs), state.cat !== "all");
    continue;
  }

  if (!html.includes("sect-body")) {
    html += `<div class="empty">${esc(t("empty_sets"))}</div>`;
  }
  page.innerHTML = html;
  wireChips(page);
  const sortSel = page.querySelector("[data-sort]");
  if (sortSel) {
    sortSel.addEventListener("change", () => {
      state.sort = sortSel.value;
      persistAssemblyPrefs();
      renderAll();
    });
  }
  page.querySelectorAll("[data-tog]").forEach((b) =>
    b.addEventListener("click", () => {
      const k = b.dataset.tog;
      state.togs[k] = !state.togs[k];
      persistAssemblyPrefs();
      renderAll();
    }));
  $("#counter").textContent = shown ? t("sets_count", { n: shown }) : "";
}


// ---------- misc crafting tab (spectres, materials, prints, …) ----------

/** Direct icon from a known pic file name (no state.meta lookup needed). */
function picHtml(pic) {
  if (!pic) return "";
  return `<img class="ico" loading="lazy" src="${CDN_IMG}${encodeURIComponent(pic)}" alt="" `
    + `onerror="this.remove()" referrerpolicy="no-referrer">`;
}

function junkGroupOf(o) {
  const ty = (o.itemType || "").toLowerCase();
  if (/forma|catalyst|utilityunlocker/.test(ty)) return "upgrades";
  if (ty.includes("/recipes/components/") || /spectre|ball|amberstar/.test(ty)) return "spectres";
  if (ty.includes("/mechs/")) return "mechs";
  if (ty.includes("archwing")) return "archwing";
  if (ty.includes("prospecting") || ty.includes("deimosrecipes") || ty.includes("eidolonrecipes")) return "materials";
  if (/kubrow|zanuka|moa|synthicator|mantys|pet/.test(ty)) return "pets";
  if (ty.includes("abilityoverrides")) return "abilities";
  return "other";
}

function renderJunk() {
  const asm = state.game?.assembly;
  const page = $("#tab-junk");
  if (!asm) { page.innerHTML = `<div class="empty">${esc(t("cache_not_loaded"))}</div>`; return; }
  const q = norm(state.query);
  const others = (asm.others || []).filter((o) =>
    !q || norm(o.nameRu || "").includes(q) || norm(o.name).includes(q));

  const order = ["spectres", "upgrades", "materials", "mechs", "archwing", "pets", "abilities", "other"];
  let html = "";
  let shown = 0;
  for (const key of order) {
    const items = others.filter((o) => junkGroupOf(o) === key);
    if (!items.length) continue;
    shown += items.length;
    const rows = items.map((o) => {
      const count = o.count > 1 ? `<span class="qty">×${fmt(o.count)}</span>` : "";
      const have = `<span class="badge ok">${esc(t("badge_have"))}</span>`;
      const src = o.source ? `<span class="qty src">${esc(o.source)}</span>` : "";
      return `<li class="junk-row">${picHtml(o.pic)}<span class="txt">${esc(state.lang === "ru" && o.nameRu ? o.nameRu : o.name)}</span>${src}${have}${count}</li>`;
    }).join("");
    html += sectionHtml(key, t("junk_" + key), items.length, `<ul class="parts junk-list">${rows}</ul>`, false);
  }
  if (!html) {
    html = `<div class="empty">${esc(q ? t("nothing_found") : t("junk_empty"))}</div>`;
  }
  page.innerHTML = html;
  $("#counter").textContent = shown ? t("junk_count", { n: shown }) : "";
}

// ---------- timers ----------

// Cycle icons are inline SVG: the public CDN has no planet/Baro art and the
// wikis are not reachable, so everything is drawn locally.
function cycIcon(kind) {
  const wrap = (inner) => `<svg class="cyc-ico" viewBox="0 0 24 24" aria-hidden="true">${inner}</svg>`;
  switch (kind) {
    case "cetus":
      return wrap(`<circle cx="12" cy="12" r="10" fill="#4a7c3f"/><ellipse cx="9" cy="9" rx="4" ry="2.4" fill="#35612e" transform="rotate(-20 9 9)"/><ellipse cx="15.5" cy="15" rx="3.4" ry="2" fill="#35612e" transform="rotate(15 15.5 15)"/><circle cx="4.5" cy="4.5" r="1.5" fill="#9db98c"/>`);
    case "vallis":
      return wrap(`<circle cx="12" cy="12" r="10" fill="#cfe3ee"/><path d="M4 9 L11 12 L9 20 M14 3 L13 10 L20 13" stroke="#8fb6cc" stroke-width="1.4" fill="none"/><circle cx="16" cy="17" r="2.5" fill="#a9cbdd"/>`);
    case "cambion":
      return wrap(`<circle cx="12" cy="12" r="10" fill="#7c1f3d"/><path d="M5 8 Q12 12 10 19 M13 3 Q14 10 20 12" stroke="#c8436b" stroke-width="1.5" fill="none"/><circle cx="8" cy="15" r="1.4" fill="#e06a8d"/>`);
    case "zariman":
      return wrap(`<circle cx="12" cy="12" r="10" fill="#6e7a8a"/><path d="M3 12 H21 M12 3 V21" stroke="#525c6b" stroke-width="2"/><rect x="10" y="10" width="4" height="4" fill="#57c7c0"/>`);
    case "duviri":
      return wrap(`<circle cx="12" cy="12" r="10" fill="#41703a"/><path d="M2.5 14.5 Q12 9 21.5 14.5" stroke="#d4af37" stroke-width="1.6" fill="none"/><path d="M7 6 L10 10 L8 13" stroke="#2c5227" stroke-width="1.4" fill="none"/>`);
    case "baro":
      return wrap(`<path d="M12 2 L20 12 L12 22 L4 12 Z" fill="none" stroke="#d4af37" stroke-width="2"/><path d="M12 7 L16.5 12 L12 17 L7.5 12 Z" fill="#d4af37"/>`);
    default: return "";
  }
}

// Russian names taken from the game's own lang.json (SolNode strings).
const CYCLES = [
  { key: "cetusCycle", icon: "cetus", ru: "Равнины Эйдолона", en: "Plains of Eidolon",
    state: (c, L) => ({
      text: c.isDay !== false ? (L === "ru" ? "День" : "Day") : (L === "ru" ? "Ночь" : "Night"),
      cls: c.isDay !== false ? "day" : "night" }) },
  { key: "vallisCycle", icon: "vallis", ru: "Долина Сфер", en: "Orb Vallis",
    state: (c, L) => {
      const warm = c.state === "warm" || c.isWarm === true;
      return { text: warm ? (L === "ru" ? "Тепло" : "Warm") : (L === "ru" ? "Холод" : "Cold"), cls: warm ? "day" : "night" }; } },
  { key: "cambionCycle", icon: "cambion", ru: "Камбионский Дрейф", en: "Cambion Drift",
    state: (c, L) => ({
      text: c.state === "fass" ? (L === "ru" ? "Фасс" : "Fass") : (L === "ru" ? "Вом-реактор" : "Vome"),
      cls: c.state === "fass" ? "night" : "day" }) },
  { key: "zarimanCycle", icon: "zariman", ru: "Зариман", en: "Zariman",
    state: (c, L) => {
      const corpus = c.isCorpus === true || c.state === "corpus";
      return { text: corpus ? (L === "ru" ? "Корпус" : "Corpus") : (L === "ru" ? "Гринир" : "Grineer"),
        cls: corpus ? "day" : "night" }; } },
  { key: "duviriCycle", icon: "duviri", ru: "Дувири", en: "Duviri",
    state: (c, L) => {
      const map = {
        anger: ["Гнев", "Anger"], chaos: ["Хаос", "Chaos"], calm: ["Спокойствие", "Calm"],
        gloom: ["Мрак", "Gloom"], sorrow: ["Печаль", "Sorrow"], joy: ["Радость", "Joy"],
        all: ["—", "—"],
      };
      const p = map[c.state] || [c.state, c.state];
      return { text: p[L === "ru" ? 0 : 1], cls: "" }; } },
];

const PLANET_RU = {
  Mercury: "Меркурий", Venus: "Венера", Earth: "Земля", Mars: "Марс", Jupiter: "Юпитер",
  Saturn: "Сатурн", Uranus: "Уран", Neptune: "Нептун", Pluto: "Плутон",
};
const RELAY_RU = {
  Larunda: "Ларунда", Olule: "Олуле", Strata: "Страта", Veles: "Велес",
  Kelpie: "Келпи", Mot: "Мот", Erpo: "Эрпо", Kronia: "Крония",
};

// "Larunda Relay (Mercury)" → «Ларунда · Меркурий» in ru, untouched in en.
function relayLabel(loc) {
  if (!loc) return "";
  if (state.lang !== "ru") return loc;
  const m = loc.match(/^(.+?)\s+Relay\s*\((.+)\)$/);
  if (m) return `${RELAY_RU[m[1]] || m[1]} · ${PLANET_RU[m[2]] || m[2]}`;
  return loc.replace(/\((\w+)\)/, (_, p) => `(${PLANET_RU[p] || p})`);
}

// Fissure tiers as warframestat.us reports them (Lith…Omnia).
const TIER_RU = {
  Lith: "Лит", Meso: "Мезо", Neo: "Нео", Axi: "Акси", Requiem: "Реквием", Omnia: "Омния",
};
const FACTION_RU = {
  Grineer: "Гринир", Corpus: "Корпус", Infested: "Инфестированные", Corrupted: "Порчённые",
};
const MISSION_RU = {
  Defense: "Оборона", Exterminate: "Уничтожение", Survival: "Выживание",
  Interception: "Перехват", Rescue: "Спасение", Capture: "Захват", Spy: "Шпионаж",
  Excavation: "Раскопки", "Mobile Defense": "Подвижная оборона", Assault: "Штурм",
  Sabotage: "Диверсия", Sanctuary: "Святилище", Recolonization: "Реколонизация",
  Rush: "Прорыв", Free: "Свободный рейд", Puzzle: "Головоломка",
};

/** «Koro (Kuva Fortress)» → RU planet name in parentheses. */
function nodeLabel(node) {
  if (!node || state.lang !== "ru") return node || "";
  return node.replace(/\(([^)]+)\)/, (_, p) => `(${PLANET_RU[p] || p})`);
}
function missionLabel(ty) {
  return state.lang === "ru" ? (MISSION_RU[ty] || ty) : (ty || "");
}

// Eta element that the per-second tick updates without re-rendering.
function etaHtml(expiry, prefix) {
  const eta = countdown(expiry);
  if (!eta) return "";
  const text = prefix ? t(prefix.key, { t: eta.text }) : eta.text;
  return `<div class="eta ${eta.over ? "over" : ""}" data-exp="${esc(expiry)}" data-prefix="${esc(prefix ? prefix.key : "")}">${esc(text)}</div>`;
}

// Dedicated mastery page: current rank, forma and mastery of every owned
// item, so the level is always visible even after a Forma reset.
function renderLevels() {
  const page = $("#tab-levels");
  const inv = state.game?.inventory;
  if (!inv) { page.innerHTML = `<div class="empty">${esc(t("cache_not_loaded"))}</div>`; return; }
  const rows = [];
  for (const e of inv.equipment || []) {
    const it = e.item || e;
    const ty = it.itemType || "";
    if (!ty) continue;
    const max40 = /kuva|coda|dogmat/i.test(ty);
    const mi = masteryInfo(ty, e.category, it.xp ?? 0, it.polarized ?? 0, max40);
    rows.push({ ty, cat: e.category, xp: it.xp, pol: it.polarized ?? 0, mi });
  }
  rows.sort((a, b) => (b.mi.rank - a.mi.rank) || a.ty.localeCompare(b.ty));
  const html = rows.map((r) => {
    const nm = nameFor(r.ty) || r.ty.split("/").pop();
    const badges = [];
    if (r.xp == null) {
      badges.push(`<span class="badge" title="${esc(t("badge_foundry"))}">${esc(t("badge_foundry"))}</span>`);
    } else {
      badges.push(`<span class="badge mastery-b">${r.mi.maxed ? r.mi.rank : `${r.mi.rank}/${r.mi.cap}`}</span>`);
      if (r.mi.maxed) badges.push(`<span class="badge ok" title="${esc(t("m_mastered"))}">✓</span>`);
    }
    if (r.pol) badges.push(`<span class="badge" title="${esc(t("m_forma"))}">⬡${r.pol}</span>`);
    return `<div class="lvrow"><span class="lvname">${esc(nm)}</span>`
      + `<span class="lvcat">${esc(categoryLabel(r.cat))}</span>${badges.join("")}</div>`;
  }).join("");
  page.innerHTML = `<div class="lvlist">${html}</div>`;
}

function renderTimers() {
  const ws = state.worldstate;
  const page = $("#tab-timers");
  if (!ws) { page.innerHTML = `<div class="empty">${esc(t("worldstate_loading"))}</div>`; return; }
  const L = state.lang;
  let html = "";

  // Baro (top of the tab, green while present; countdown to arrival otherwise).
  const trader = ws.voidTrader;
  if (trader) {
    const active = !trader.activation || new Date(trader.activation).getTime() <= Date.now();
    html += `<div class="card timer baro-card ${active ? "here" : ""}">
      <div class="title">${cycIcon("baro")}<span>${esc(t("baro_title"))}${active ? " · " + esc(t("baro_arrived")) : ""}</span></div>
      <div class="sub">${esc(relayLabel(trader.location))}</div>
      ${active ? etaHtml(trader.expiry, { key: "baro_leaves" }) : etaHtml(trader.activation, { key: "baro_arrives" })}</div>`;
    // His wares, localized via the game's own lang.json (enriched server-side).
    const wares = (trader.inventory || []).filter((it) => it && (it.item || it.nameRu));
    if (active && wares.length) {
      const rows = wares.map((it) => {
        const nm = state.lang === "ru" && it.nameRu ? it.nameRu : (it.item || it.nameRu || "?");
        const duc = it.ducats ? `<span class="badge">◈ ${fmt(it.ducats)}</span>` : "";
        const cr = it.credits ? `<span class="qty">${fmt(it.credits)} ₵</span>` : "";
        return `<li class="junk-row">${picHtml(it.pic)}<span class="txt">${esc(nm)}</span>${duc}${cr}</li>`;
      }).join("");
      html += `<h2 class="section">${esc(t("baro_wares"))}</h2><ul class="parts junk-list">${rows}</ul>`;
    }
  }

  // Planet cycles.
  html += `<h2 class="section">${esc(t("cyc_title"))}</h2><div class="cycle-row">`;
  for (const meta of CYCLES) {
    const c = ws[meta.key];
    if (!c) continue;
    const st = meta.state(c, L);
    const eta = countdown(c.expiry);
    html += `<div class="cycle"><div class="where">${cycIcon(meta.icon)}<span>${esc(L === "ru" ? meta.ru : meta.en)}</span></div>
      <div class="state ${esc(st.cls)}">${esc(st.text)}</div>
      <div class="eta" data-exp="${esc(c.expiry || "")}">${eta ? eta.text : ""}</div></div>`;
  }
  html += `</div>`;

  // Sortie.
  const sortie = ws.sortie;
  if (sortie) {
    const variants = (sortie.variants || [])
      .map((v) => `<div class="sub">${esc(missionLabel(v.missionType))} — ${esc(v.modifier || "")} · ${esc(nodeLabel(v.node))}</div>`)
      .join("");
    const fac = L === "ru" ? (FACTION_RU[sortie.faction] || sortie.faction) : sortie.faction;
    html += `<h2 class="section">${esc(t("sortie_title"))}</h2>
      <div class="card timer"><div class="title">${esc(fac || "")}${sortie.boss ? " · " + esc(sortie.boss) : ""}</div>${variants}
      ${etaHtml(sortie.expiry, { key: "timer_ends" })}</div>`;
  }

  // Events.
  const events = ws.events || [];
  if (events.length) {
    html += `<h2 class="section">${esc(t("ev_title"))}</h2><div class="timer-grid">` + events
      .map((e) => `<div class="card timer"><div class="title">${esc(e.description || e.tag || "")}</div>
        <div class="sub">${esc(nodeLabel(e.node))}</div>${etaHtml(e.expiry)}</div>`)
      .join("") + `</div>`;
  }

  // Fissures — collapsed by default; the tick no longer re-renders this tab,
  // so expanding it stays expanded.
  const fiss = ws.fissures || [];
  if (fiss.length) {
    html += `<details class="fissures"><summary>${esc(t("fiss_title"))} (${fiss.length})</summary>
      <div class="timer-grid">` + fiss
      .slice(0, 40)
      .map((f) => {
        const tier = L === "ru" ? (TIER_RU[f.tier] || f.tier) : f.tier;
        const hard = f.isStorm
          ? `<span class="badge">⛈ ${esc(L === "ru" ? "Шторм" : "Storm")}</span>`
          : f.isHard ? `<span class="badge">${esc(t("fiss_hard"))}</span>` : "";
        return `<div class="card timer"><div class="title">${esc(tier || "")} · ${esc(missionLabel(f.missionType))} ${hard}</div>
          <div class="sub">${esc(nodeLabel(f.node))}</div>${etaHtml(f.expiry)}</div>`;
      })
      .join("") + `</div></details>`;
  }

  page.innerHTML = html;
}

// Update countdown texts in place — never re-render whole tabs on tick.
function tickEtas() {
  document.querySelectorAll("[data-exp]").forEach((el) => {
    const c = countdown(el.dataset.exp);
    if (!c) return;
    const pkey = el.dataset.prefix;
    el.textContent = pkey ? t(pkey, { t: c.text }) : c.text;
    el.classList.toggle("over", c.over);
  });
  renderBaroBanner();
}

// ---------- settings ----------

function wireSettings() {
  const s = loadSettings();
  const dirEl = $("#set-cache-dir");
  const keyEl = $("#set-key");
  const ivEl = $("#set-iv");
  dirEl.value = s.cachePath || "";
  keyEl.value = s.keyHex || "";
  ivEl.value = s.ivHex || "";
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
  $("#lang-ru").addEventListener("click", () => setLang("ru"));
  $("#lang-en").addEventListener("click", () => setLang("en"));
}

// ---------- i18n application ----------

function setLang(lang) {
  state.lang = lang;
  localStorage.setItem(LANG_KEY, lang);
  applyI18n();
  renderAll();
}

function applyI18n() {
  document.documentElement.lang = state.lang;
  document.querySelectorAll("[data-i18n]").forEach((el) => {
    el.textContent = t(el.dataset.i18n);
  });
  document.querySelectorAll("[data-i18n-ph]").forEach((el) => {
    el.placeholder = t(el.dataset.i18nPh);
  });
  $("#lang-ru").classList.toggle("ghost", state.lang !== "ru");
  $("#lang-en").classList.toggle("ghost", state.lang !== "en");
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
  else if (state.tab === "junk") renderJunk();
  else if (state.tab === "timers") renderTimers();
  else if (state.tab === "levels") renderLevels();
}

document.querySelectorAll(".tab").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".tab").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".tab-panel").forEach((p) => p.classList.remove("active"));
    btn.classList.add("active");
    state.tab = btn.dataset.tab;
    state.cat = "all"; // reset category filter on tab switch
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
  // Only update countdown texts in place; never re-render tabs here,
  // so <details> (fissures, sections) keep their open/closed state.
  setInterval(tickEtas, 1000);
  setInterval(() => loadWorldstate(true), 5 * 60 * 1000);
})();