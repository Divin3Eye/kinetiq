"""Rebrand user-visible strings EffectCraft -> Kinetiq (string literals in Rust sources only).

Keeps internal identifiers, crate names and file-format markers so upstream merges and old projects keep working.
Re-runnable after merging upstream:  python kinetiq/tools/rebrand.py [--dry]
"""
import re, sys, pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
NAME = "Kinetiq"
# literals that are data / format markers / tests, not branding
KEEP = {
    '"EffectCraftData"', '"Rec.709 Gamma 2.4 (EffectCraft)"', '"EffectCraftInstanceTest-Black"',
}
# literals containing these stay as-is (credits to the upstream project)
KEEP_SUB = ("EffectCraft contributors", "EffectCraft engine")
# ArtCraft is a trademark: forks must not show it. Exact literal swaps first, then generic EffectCraft->Kinetiq.
SWAPS = {
    '"Join the ArtCraft Discord..."': '"Kinetiq Community..."',
    '"Join the ArtCraft Discord"': '"Kinetiq Community"',
    '"Join the ArtCraft community on Discord"': '"Join the Kinetiq community"',
    '"ArtCraft Website"': '"Kinetiq Website"',
    '"ArtCraft website"': '"Kinetiq website"',
    '"Other ArtCraft Apps"': '"Related Open-Source Apps"',
    '"More ArtCraft apps"': '"Related open-source apps"',
    '"EffectCraft on getartcraft.com"': '"Kinetiq Website"',
    '"EffectCraft on GitHub"': '"Based on EffectCraft engine (GitHub)"',
}
STR = re.compile(r'"(?:[^"\\\n]|\\.)*"')
dry = "--dry" in sys.argv
changed_files = changed_lits = 0
for p in list((ROOT / "apps").rglob("*.rs")) + list((ROOT / "crates").rglob("*.rs")):
    rel = p.relative_to(ROOT).as_posix()
    if "/tests/" in rel or rel.endswith("_test.rs"):
        continue
    src = p.read_text(encoding="utf-8")
    n = 0
    def sub(m):
        global n
        lit = m.group(0)
        if lit in SWAPS:
            n += 1
            return SWAPS[lit]
        if "ArtCraft family" in lit:
            n += 1
            return lit.replace("Part of the ArtCraft family of creative apps.", "Built on the open-source EffectCraft engine (MIT/Apache-2.0).")
        if "EffectCraft" not in lit or lit in KEEP or any(k in lit for k in KEEP_SUB):
            return lit
        n += 1
        return lit.replace("EffectCraft", NAME)
    out = STR.sub(sub, src)
    # plain-text menu table rows (menus.rs) are not string literals
    for a, b in (("Join the ArtCraft Discord...", "Kinetiq Community..."), ("ArtCraft Website", "Kinetiq Website")):
        if a in out and rel.endswith("menus.rs"):
            out = out.replace(a, b); n += 1
    if n:
        changed_files += 1; changed_lits += n
        if not dry:
            p.write_text(out, encoding="utf-8")
print(f"{'would change' if dry else 'changed'} {changed_lits} literals in {changed_files} files")
