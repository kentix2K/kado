# Listes de relecture : chaque carte en regard du sens anglais des dictionnaires.
#   python -I tools/make_review.py <dossier des dictionnaires> <dossier de sortie>
import gzip, html, json, re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC, OUT = Path(sys.argv[1]), Path(sys.argv[2])
OUT.mkdir(parents=True, exist_ok=True)
rows = [l.split("\t") for l in (ROOT / "data/extra.tsv").read_text(encoding="utf8").splitlines()]

kd = {}
for c in gzip.open(SRC / "kanjidic2.xml.gz", "rt", encoding="utf8").read().split("<character>")[1:]:
    kd[re.search(r"<literal>(.+?)<", c)[1]] = [html.unescape(x) for x in re.findall(r"<meaning>([^<]*)<", c)]

need = {r[1][1:] for r in rows if r[0] == "d"}
eng = {}
for e in gzip.open(SRC / "JMdict.gz", "rt", encoding="utf8").read().split("<entry>")[1:]:
    seq = re.search(r"<ent_seq>(\d+)", e)[1]
    if seq not in need:
        continue
    senses = []
    for s in re.findall(r"<sense>.*?</sense>", e, re.S):
        g = [html.unescape(x) for x in re.findall(r"<gloss(?: g_type=\"\w+\")?>([^<]*)<", s)]
        if g:
            senses.append(", ".join(g[:2]))
    eng[seq] = senses

lists = {"j": [], "d": []}
for r in rows:
    if r[0] == "j":
        lists["j"].append(f"{r[3]}|{', '.join(kd[r[3]][:6])}|{r[2]}")
    elif r[0] == "d":
        e = " / ".join(eng[r[1][1:]][:3])
        if len(e) > 60:
            e = e[:60]
        n = len(lists["d"])
        lists["d"].append(f"{n} {r[4] or '-'} {r[3]}{'(' + r[7] + ')' if r[7] else ''}|{e}|{r[2]}")
for d, size in (("j", 550), ("d", 500)):
    for i in range(0, len(lists[d]), size):
        (OUT / f"{d}{i // size:02}.txt").write_text("\n".join(lists[d][i:i + size]), encoding="utf8")
v = [c for c in json.loads((ROOT / "data/cards.json").read_text(encoding="utf8"))["cards"]]
(OUT / "c.txt").write_text("\n".join(
    f"{c['id']} {c['deck']} {c.get('kanji', '')} {c['kana']}|{c.get('fr', '')}|{c.get('filled', '')}{c.get('form', '')} {c.get('base', '')}|{c.get('note', '')}"
    for c in v), encoding="utf8")
print({k: (len(x), sum(map(len, x))) for k, x in lists.items()}, len(v))
