JSON.stringify({
  frost: state.game.assembly.sets.filter((s) => /frost|крио/i.test(s.name + (s.nameRu || ""))).map((s) => ({ n: s.name, ru: s.nameRu, kind: s.kind, owned: s.owned })),
  voidrig: state.game.assembly.sets.filter((s) => /voidrig|войдриг/i.test(s.name + (s.nameRu || ""))).map((s) => ({ n: s.name, ru: s.nameRu, kind: s.kind, owned: s.owned })),
  junk: [...document.querySelectorAll('#tab-junk details.sect')].map((d) => d.querySelector("summary")?.textContent.trim()),
  junkOther: (document.querySelector('#tab-junk')?.textContent || "").slice(0, 0),
})
