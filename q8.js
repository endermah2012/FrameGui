(() => {
  const nc = state.game.assembly.sets.filter((s) => s.craftable === false && !s.owned);
  const pat = {};
  for (const s of nc) {
    const n = s.name.toLowerCase();
    const k = /kuva/.test(n) ? "kuva" : /tenet/.test(n) ? "tenet" : /coda/.test(n) ? "coda" : /^mk1/.test(n) ? "mk1" : /umbra/.test(n) ? "umbra" : "OTHER";
    pat[k] = (pat[k] || 0) + 1;
  }
  const others = nc.filter((s) => { const n = s.name.toLowerCase(); return !/kuva|tenet|coda|^mk1|umbra/.test(n); }).map((s) => s.name);
  return JSON.stringify({ total: nc.length, pat, others: others.slice(0, 60), otherCount: others.length });
})()
