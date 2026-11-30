# Génère data/extra.tsv : hiragana, katakana, kanji usuels, DLC 1. Lancé une fois, hors du build.
#   python -I tools/make_extra.py <dossier contenant JMdict.gz et kanjidic2.xml.gz>
# Colonnes : paquet, id, français ou rōmaji, japonais, kanji, note, forme, variantes (séparées par |).
# Ne jamais changer les id : ils portent la progression.
import gzip, html, json, re, sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = Path(sys.argv[1])
out = []


def add(*cols):
    out.append("\t".join(re.sub(r"[\t\r\n]+", " ", c).strip() for c in cols))


# --- kana -------------------------------------------------------------------
SEION = [("a i u e o", "あいうえお"), ("ka ki ku ke ko", "かきくけこ"), ("sa shi su se so", "さしすせそ"),
         ("ta chi tsu te to", "たちつてと"), ("na ni nu ne no", "なにぬねの"), ("ha hi fu he ho", "はひふへほ"),
         ("ma mi mu me mo", "まみむめも"), ("ya yu yo", "やゆよ"), ("ra ri ru re ro", "らりるれろ"),
         ("wa o n", "わをん")]
DAKU = [("ga gi gu ge go", "がぎぐげご"), ("za ji zu ze zo", "ざじずぜぞ"),
        ("da ji zu de do", "だぢづでど"), ("ba bi bu be bo", "ばびぶべぼ")]
HAN = [("pa pi pu pe po", "ぱぴぷぺぽ")]
YOON = [("き", "ky"), ("し", "sh"), ("ち", "ch"), ("に", "ny"), ("ひ", "hy"), ("み", "my"), ("り", "ry")]
YDAKU = [("ぎ", "gy"), ("じ", "j"), ("び", "by"), ("ぴ", "py")]
ALT = {"shi": "si", "chi": "ti", "tsu": "tu", "fu": "hu", "ji": "zi", "を": "wo", "ぢ": "di|dji", "づ": "du|dzu",
       "ん": "nn|n'"}
for c, k in (("sh", "sy"), ("ch", "ty"), ("j", "jy|zy")):
    for v in "auo":
        ALT[c + v] = "|".join(x + v for x in k.split("|"))
FOREIGN = [("ファ", "fa"), ("フィ", "fi"), ("フェ", "fe"), ("フォ", "fo"), ("ティ", "ti"), ("ディ", "di"),
           ("トゥ", "tu"), ("ドゥ", "du"), ("デュ", "dyu"), ("シェ", "she"), ("ジェ", "je"), ("チェ", "che"),
           ("ウィ", "wi"), ("ウェ", "we"), ("ウォ", "wo"), ("ヴ", "vu"), ("ヴァ", "va"), ("ヴィ", "vi"),
           ("ヴェ", "ve"), ("ヴォ", "vo"), ("ツァ", "tsa")]
FALT = {"ti": "thi", "di": "dhi", "tu": "twu", "du": "dwu"}


def kata(s):
    return "".join(chr(ord(c) + 0x60) if "ぁ" <= c <= "ゖ" else c for c in s)


def kana(deck, conv):
    def one(k, r, kind, note=""):
        add(deck, deck + "".join(f"{ord(c):x}" for c in conv(k)), r, conv(k), "", note, kind,
            ALT.get(k) or ALT.get(r, ""))
    for kind, rows in (("Base", SEION), ("Dakuon", DAKU), ("Handakuon", HAN)):
        for r, ks in rows:
            for rr, k in zip(r.split(), ks):
                note = {"ぢ": "Série du d (ち avec dakuten)", "づ": "Série du d (つ avec dakuten)"}.get(k, "")
                one(k, rr, kind, conv(note))
    for kind, rows in (("Yōon", YOON), ("Yōon dakuon", YDAKU[:3]), ("Yōon handakuon", YDAKU[3:])):
        for k, r in rows:
            for small, v in zip("ゃゅょ", "auo"):
                one(k + small, r + v, kind)


kana("h", lambda s: s)
kana("t", kata)
for k, r in FOREIGN:
    add("t", "t" + "".join(f"{ord(c):x}" for c in k), r, k, "", "", "Sons étrangers", FALT.get(r, ""))

# --- kanji usuels -----------------------------------------------------------
# KANJIDIC n'a pas de sens français pour ceux-ci : traduits à la main.
MISSING = dict(x.split("=") for x in """挨=approcher, pousser|闇=obscurité, ténèbres|椅=chaise|畏=crainte, révérence|萎=se flétrir, se faner
咽=gorge, s'étrangler|淫=lubricité, obscène|唄=chanson|餌=appât, nourriture pour animaux|旺=florissant, vigoureux
臆=timidité, conjecture|俺=je (masculin), moi|苛=tourmenter, sévère|崖=falaise|蓋=couvercle|骸=ossements, cadavre
柿=kaki|顎=mâchoire, menton|葛=kudzu|釜=marmite, chaudron|玩=jouer, jouet|伎=habileté, acteur|畿=région de la capitale
僅=à peine, un peu|巾=tissu, serviette|稽=réfléchir, considérer|詣=visiter un temple|隙=interstice, fente
桁=poutre, chiffre (rang)|拳=poing|鍵=clé|舷=bord d'un navire|股=cuisse, entrejambe|勾=crochet, courbé|喉=gorge
梗=tige, obstruer|痕=trace, cicatrice|沙=sable|挫=écraser, se fouler|塞=boucher, forteresse|采=dé, apparence, cueillir
柵=clôture, barrière|拶=être imminent, pousser|斬=trancher, décapiter|嫉=jalousie|腫=enfler, tumeur|呪=malédiction, maudire
蹴=donner un coup de pied|拭=essuyer|尻=fesses, derrière|芯=mèche, noyau|腎=rein|裾=ourlet, bas d'un vêtement
凄=terrible, formidable|醒=se réveiller, dégriser|脊=colonne vertébrale, dos|煎=infuser, torréfier|腺=glande
詮=explication, méthode|膳=plateau-repas, petite table|遡=remonter (le courant, le temps)|爽=rafraîchissant, vif
痩=maigrir, mince|捉=saisir, attraper|遜=modeste, humble|汰=trier, sélectionner|唾=salive, cracher|堆=entasser, amas
綻=se découdre, s'ouvrir|酎=alcool distillé, shōchū|捗=avancer, progresser|椎=vertèbre|潰=écraser, détruire
諦=renoncer, abandonner|溺=se noyer|貼=coller|妬=jalousie, envier|憧=aspirer à, admirer|頓=soudain, en ordre
那=quoi|謎=énigme, mystère|鍋=casserole, marmite|捻=tordre, tourner|罵=insulter, injurier|箸=baguettes|斑=tache, moucheture
氾=déborder, inondation|汎=général, flotter|眉=sourcil|膝=genou|肘=coude|阜=colline, butte|蔽=couvrir, cacher
蔑=mépriser|蜂=abeille, guêpe|貌=apparence, visage|勃=soudain, s'élever|昧=sombre, ignorant|枕=oreiller|冥=obscurité, au-delà
麺=nouilles|餅=gâteau de riz, mochi|冶=fondre, forger|弥=de plus en plus|湧=jaillir, bouillonner|妖=ensorcelant, surnaturel
沃=fertile|藍=indigo|璃=verre, lapis|侶=compagnon|瞭=clair, évident|瑠=lapis-lazuli|賂=pot-de-vin|弄=jouer avec, manipuler
麓=pied d'une montagne|丼=bol, donburi|傲=arrogant, fier|刹=temple, instant|哺=nourrir, allaiter|喩=métaphore, comparer
嗅=sentir, flairer|嘲=se moquer, railler|毀=détruire, abîmer|彙=collection, classer|恣=arbitraire, à sa guise
惧=craindre, peur|慄=trembler, frémir|憬=aspirer à, admirer|拉=entraîner, emmener de force|摯=sérieux, sincère
曖=vague, sombre|楷=style carré (calligraphie), modèle|鬱=mélancolie, dépression|璧=disque de jade, sphère|瘍=ulcère, abcès
箋=papier à lettres, étiquette|籠=panier, cage, s'enfermer|緻=fin, minutieux|羞=honte, timidité|訃=annonce de décès
諧=harmonie|貪=avide, convoiter|踪=trace, empreinte|辣=piquant, âpre|錮=enfermer, confiner|塡=remplir, combler
頰=joue|𠮟=gronder, réprimander|剝=éplucher, arracher""".replace("\n", "|").split("|"))

kd = gzip.open(SRC / "kanjidic2.xml.gz", "rt", encoding="utf8").read()
rows = []
for c in kd.split("<character>")[1:]:
    g = re.search(r"<grade>([1-6]|8)<", c)
    if not g:
        continue
    lit = re.search(r"<literal>(.+?)<", c)[1]
    fr = [re.sub(r"[ .?!]+$", "", html.unescape(m)) for m in re.findall(r'm_lang="fr">([^<]*)<', c)]
    fr = [x for x in fr if not x.startswith("radical")] or fr
    fr = fr or [x.strip() for x in MISSING[lit].split(",")]
    on = re.findall(r'r_type="ja_on">([^<]*)<', c)
    kun = re.findall(r'r_type="ja_kun">([^<]*)<', c)
    note = " — ".join(x for x in ("On : " + "、".join(on) if on else "", "Kun : " + "、".join(kun[:6]) if kun else "") if x)
    f = re.search(r"<freq>(\d+)", c)
    grade = int(g[1])
    form = f"École, année {grade}" if grade < 8 else "Collège"
    rows.append((grade, int(f[1]) if f else 9999, lit, "; ".join(fr[:5]), note, form))
rows.sort()
for _, _, lit, fr, note, form in rows:
    add("j", f"j{ord(lit):x}", fr, lit, "", note, form, "")

# --- DLC 1 ------------------------------------------------------------------
course = json.loads((ROOT / "data/cards.json").read_text(encoding="utf8"))["cards"]
known = {(c.get("kanji", ""), c["kana"]) for c in course if c["deck"] == "v"}
known_kana = {c["kana"] for c in course if c["deck"] == "v" and not c.get("kanji")}


def clean(g):
    g = html.unescape(g).replace(" ", " ")
    g = g.replace("...", "").strip()
    if g.startswith("(") and g.endswith(")") and g.count("(") == 1:
        g = g[1:-1]
    return re.sub(r"\s+", " ", g).strip(" .;,!?")


words = []
for e in gzip.open(SRC / "JMdict.gz", "rt", encoding="utf8").read().split("<entry>")[1:]:
    if 'xml:lang="fre"' not in e or "_pri>" not in e:
        continue
    if re.search(r"<misc>&(vulg|derog|X|arch|obs|rare);", e):
        continue
    kebs = [m[1] for k in re.findall(r"<k_ele>.*?</k_ele>", e, re.S)
            if not re.search(r"&(sK|rK|iK|oK|ateji_x);", k) for m in [re.search(r"<keb>(.*?)<", k)]]
    rebs = [m[1] for r in re.findall(r"<r_ele>.*?</r_ele>", e, re.S)
            if not re.search(r"&(sk|ok|ik|rk);|<re_restr>", r) for m in [re.search(r"<reb>(.*?)<", r)]]
    if not rebs:
        continue
    if not all("ぁ" <= ch <= "ヿ" for ch in rebs[0]):
        continue
    gl = []
    for g in re.findall(r'<gloss xml:lang="fre"[^>]*>([^<]*)<', e):
        g = clean(g)
        if g and g.lower() not in [x.lower() for x in gl] and sum(map(len, gl)) + len(g) <= 90:
            gl.append(g)
        if len(gl) == 4:
            break
    if not gl:
        continue
    kanji = kebs[0] if kebs else ""
    if any((k, rebs[0]) in known for k in kebs or [""]) or (rebs[0] in known_kana and not kebs):
        continue
    nf = [int(x) for x in re.findall(r"_pri>nf(\d+)<", e)]
    score = min(nf or [49]) - 14 * ("_pri>ichi1<" in e) - 6 * ("_pri>spec1<" in e)
    seq = re.search(r"<ent_seq>(\d+)", e)[1]
    alts = [r for r in dict.fromkeys(rebs[1:]) if r != rebs[0]][:4]
    verb = "v" if re.search(r"<pos>&v5u", e) else ""
    words.append((score, int(seq), "; ".join(gl), rebs[0], kanji, verb, "|".join(alts)))
words.sort()
print("mots disponibles :", len(words))
for _, seq, fr, k, kanji, verb, alts in words[:10000]:
    add("d", f"d{seq}", fr, k, kanji, "", verb, alts)

# --- relecture : francais (et parfois lecture) corriges, par id ----------------
fixes = [l.split("	") for l in (ROOT / "data/corrections.tsv").read_text(encoding="utf8").splitlines()]
fixes = {i: (fr, kana_) for i, fr, kana_ in fixes}
for n, l in enumerate(out):
    c = l.split("	")
    fr, reading = fixes.pop(c[1], ("", ""))
    if fr:
        c[2] = fr
    if reading:
        c[7] = "|".join([c[3]] + [a for a in c[7].split("|") if a and a != reading])
        c[3] = reading
    if c[0] == "j":
        c[2] = c[2].replace("; (kokuji)", "").replace("; 10**32", "")
    out[n] = "	".join(c)
assert not fixes, fixes

ids = [l.split("\t")[1] for l in out]
assert len(ids) == len(set(ids)) and not set(ids) & {c["id"] for c in course}
assert all(l.count("\t") == 7 for l in out)
(ROOT / "data/extra.tsv").write_bytes(("\n".join(out) + "\n").encode("utf8"))
print({d: sum(l[0] == d for l in out) for d in "htjd"})
