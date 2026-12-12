JSON.stringify(state.game.assembly.sets.filter((s) => s.kind === "weapon" && (s.weaponClass === "melee" || s.weaponClass === null)).map((s) => s.name + (s.craftable ? "" : " [nc]")))
