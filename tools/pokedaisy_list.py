#!/usr/bin/env python3
"""slotPlus 3.4: write crates/slot-store/data/pokedaisy_roms.txt, the games PokeDaisy supports
(for Add Game to PokeDaisy), from PokeDaisy's own `website/src/data/compat.json`, the tables its
app exports for its website's ROM check (the same rules as its CompanionSupport.isSupported).

    tools/pokedaisy_list.py <pokedaisy source>/website/src/data/compat.json [label]

Lines (see crates/slot-store/src/pokedaisy_add.rs):
    max <bytes>                          retail GBA carts are no bigger
    base <code> <title>                  FireRed / Emerald: known by hash only
    hackcode <code> <title>              a hack's own game code: known by hash only
    retail <code> <revs,...> <title>     other GBA retail carts, by code and revision
    title <sha1> <title>                 a retail FireRed / Emerald (and others), by hash
    hack <sha1> <title>                  a GBA ROM hack, by hash
    dump <code> <rev> <end> <a-z;...> <sha1> <retail sha1>   a trimmed or save-patched dump
    table <code> <min size> <magic> <format> <layout> <search> <title>   a hack with its own table
    gb <sha1> <title>                    a Game Boy / Game Boy Color game, by hash
    ds <code> <rev> <title>              a DS retail cart, by code and revision
DS hacks are left out: PokeDaisy reads them only on Android.
"""
import json
import sys
from pathlib import Path

src = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
label = sys.argv[2] if len(sys.argv) > 2 else "main"
out = [
    "# PokeDaisy's supported games, from its website/src/data/compat.json "
    f"({label}), by tools/pokedaisy_list.py. Don't edit by hand.",
    f"max {src['maxBaseSize']}",
]
for code, title in sorted(src["baseCodes"].items()):
    out.append(f"base {code} {title}")
for code, title in sorted(src.get("hackCodes", {}).items()):
    out.append(f"hackcode {code} {title}")
for r in sorted(src["retail"], key=lambda r: r["code"]):
    out.append(f"retail {r['code']} {','.join(map(str, r['revs']))} {r['title']}")
for sha, title in sorted(src["titles"].items()):
    out.append(f"title {sha} {title}")
for h in sorted(src["hacks"], key=lambda h: (h["title"], h.get("version", ""))):
    name = h["title"] + (f" {h['version']}" if h.get("version") else "")
    out.append(f"hack {h['sha1']} {name}")
for d in src.get("retailDumps", []):
    ranges = ";".join(f"{a}-{z}" for a, z in d["ranges"])
    out.append(f"dump {d['code']} {d['rev']} {d['end']} {ranges} {d['sha1']} {d['retailSha1']}")
for t in src.get("tableHacks", []):
    out.append(
        f"table {t['code']} {t['minSize']} {t['magic']} {t['format']} {t['layout']} "
        f"{t['search']} {t['title']}"
    )
for g in sorted(src["gameBoy"], key=lambda g: g["title"]):
    out.append(f"gb {g['sha1']} {g['title']}")
for d in sorted(src.get("ds", []), key=lambda d: (d["code"], d["rev"])):
    out.append(f"ds {d['code']} {d['rev']} {d['title']}")
dest = Path(__file__).resolve().parent.parent / "crates/slot-store/data/pokedaisy_roms.txt"
dest.write_text("\n".join(out) + "\n", encoding="utf-8")
print(f"wrote {dest} ({len(out)} lines)")
