/* Fonctions pures : conversion rōmaji → kana, normalisation, correction des réponses. */

const KANA_VOWELS = {
  あ: 'あかがさざただなはばぱまやらわぁゃ',
  い: 'いきぎしじちぢにひびぴみりぃ',
  う: 'うくぐすずつづぬふぶぷむゆるぅゅ',
  え: 'えけげせぜてでねへべぺめれぇ',
  お: 'おこごそぞとどのほぼぽもよろをぉょ',
};
const VOWEL_OF = {};
for (const v in KANA_VOWELS) for (const ch of KANA_VOWELS[v]) VOWEL_OF[ch] = v;

const ROMAJI = (() => {
  const R = {};
  const V = ['a', 'i', 'u', 'e', 'o'];
  const rows = {
    '': 'あいうえお', k: 'かきくけこ', g: 'がぎぐげご', s: 'さしすせそ', z: 'ざじずぜぞ',
    t: 'たちつてと', d: 'だぢづでど', n: 'なにぬねの', h: 'はひふへほ', b: 'ばびぶべぼ',
    p: 'ぱぴぷぺぽ', m: 'まみむめも', r: 'らりるれろ',
  };
  for (const c in rows) V.forEach((v, i) => { R[c + v] = rows[c][i]; });
  Object.assign(R, { ya: 'や', yu: 'ゆ', yo: 'よ', wa: 'わ', wo: 'を', shi: 'し', chi: 'ち', tsu: 'つ', fu: 'ふ', ji: 'じ' });
  const yoon = { ky: 'き', gy: 'ぎ', sh: 'し', sy: 'し', ch: 'ち', ty: 'ち', j: 'じ', jy: 'じ', zy: 'じ', ny: 'に', hy: 'ひ', by: 'び', py: 'ぴ', my: 'み', ry: 'り' };
  const small = { a: 'ゃ', u: 'ゅ', o: 'ょ' };
  for (const c in yoon) for (const v in small) R[c + v] = yoon[c] + small[v];
  Object.assign(R, {
    she: 'しぇ', che: 'ちぇ', je: 'じぇ', fa: 'ふぁ', fi: 'ふぃ', fe: 'ふぇ', fo: 'ふぉ',
    thi: 'てぃ', dhi: 'でぃ', wi: 'うぃ', we: 'うぇ', va: 'ゔぁ', vi: 'ゔぃ', vu: 'ゔ', ve: 'ゔぇ', vo: 'ゔぉ',
  });
  return R;
})();

function romajiToHira(input) {
  let s = input.toLowerCase()
    .replace(/ā/g, 'aa').replace(/ī/g, 'ii').replace(/ū/g, 'uu').replace(/ē/g, 'ee').replace(/ō/g, 'ou');
  let out = '';
  let i = 0;
  while (i < s.length) {
    const c = s[i];
    if (!/[a-z'\-]/.test(c)) { out += c; i++; continue; }
    if (c === '-') { out += 'ー'; i++; continue; }
    if (c === "'") { i++; continue; }
    if (/[bcdfghjkmpqrstvwyz]/.test(c) && s[i + 1] === c) { out += 'っ'; i++; continue; }
    if (c === 't' && s[i + 1] === 'c' && s[i + 2] === 'h') { out += 'っ'; i++; continue; }
    let m = null;
    for (const len of [3, 2, 1]) {
      const k = s.substr(i, len);
      if (k.length === len && ROMAJI[k]) { m = k; break; }
    }
    if (m) { out += ROMAJI[m]; i += m.length; continue; }
    if (c === 'n') {
      out += 'ん';
      i += (s[i + 1] === 'n' && !/[aiueoy]/.test(s[i + 2] || '')) ? 2 : 1;
      continue;
    }
    out += c; i++;
  }
  return out;
}

const hasLatin = s => /[a-zA-Zāīūēō]/.test(s);
const kataToHira = s => s.replace(/[ァ-ヶ]/g, c => String.fromCharCode(c.charCodeAt(0) - 0x60));

/* Forme de comparaison d'une réponse en kana. */
function normKana(s) {
  s = romajiToHira(String(s));
  s = kataToHira(s);
  s = s.replace(/[\s　。、．，,.!?！？・「」『』（）()~～＿…:;«»"]/g, '');
  let out = '';
  for (const ch of s) {
    if (ch === 'ー') { const prev = out[out.length - 1]; out += VOWEL_OF[prev] || 'ー'; }
    else out += ch;
  }
  s = out;
  s = s.replace(/じゃあり/g, 'ではあり');
  s = s.replace(/^わたしは/, '');
  s = s.replace(/にいき/g, 'へいき').replace(/にかえり/g, 'へかえり');
  return s;
}

/* Forme de comparaison d'une réponse en français. strip = sans article ni « se », « être » en tête. */
function normFr(s, strip) {
  s = String(s).toLowerCase().replace(/œ/g, 'oe').replace(/\([^)]*\)/g, ' ').replace(/[’`]/g, "'");
  s = s.replace(/[.,;:!?«»"…]/g, ' ').replace(/\s+/g, ' ').trim();
  if (strip) {
    let prev;
    do {
      prev = s;
      s = s.replace(/^(le|la|les|un|une|des|du|de la|de|se|à|au|aux|être) /, '').replace(/^(l|d|s)'/, '');
    } while (s !== prev);
  }
  s = s.normalize('NFD').replace(/[\u0300-\u036f]/g, '');
  return s.replace(/[^a-z0-9]/g, ' ').replace(/\s+/g, ' ').trim();
}
const frVariants = s => [...new Set([normFr(s, false), normFr(s, true)])].filter(Boolean);

function levenshtein(a, b) {
  if (a === b) return 0;
  const m = a.length, n = b.length;
  if (!m) return n;
  if (!n) return m;
  let prev = Array.from({ length: n + 1 }, (_, j) => j);
  for (let i = 1; i <= m; i++) {
    const cur = [i];
    for (let j = 1; j <= n; j++) {
      cur[j] = Math.min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (a[i - 1] === b[j - 1] ? 0 : 1));
    }
    prev = cur;
  }
  return prev[n];
}

const isPhrase = fr => /[.?!]$/.test(fr.replace(/\s*\([^)]*\)\s*$/, ''));

function frAlternatives(card) {
  const list = [];
  const main = card.fr.replace(/\([^)]*\)/g, ' ');
  if (isPhrase(card.fr)) list.push(main);
  else list.push(...main.split(/[,;\/]/));
  if (card.frHidden) list.push(...card.frHidden.split(','));
  return [...new Set(list.flatMap(frVariants))];
}

function kanaAlternatives(card) {
  const list = card.kana.split('／');
  if (card.alts) list.push(...card.alts);
  return [...new Set(list.map(normKana).filter(Boolean))];
}

/* Index pour accepter les synonymes du cours (même français → autre mot, même kana → autre sens). */
function buildIndex(cards) {
  const frToKana = new Map(), kanaToFr = new Map();
  for (const c of cards) {
    if (c.deck !== 'v') continue;
    c._fr = frAlternatives(c);
    c._kana = kanaAlternatives(c);
    for (const f of c._fr) { if (!frToKana.has(f)) frToKana.set(f, new Set()); c._kana.forEach(k => frToKana.get(f).add(k)); }
    for (const k of c._kana) { if (!kanaToFr.has(k)) kanaToFr.set(k, new Set()); c._fr.forEach(f => kanaToFr.get(k).add(f)); }
  }
  return { frToKana, kanaToFr };
}

/* Corrige une réponse en kana. Renvoie {ok, other} ; other = juste, mais autre mot que celui de la carte.
   Un autre mot du cours n'est accepté que si la consigne ne précise rien entre parenthèses. */
function checkKana(card, input, index) {
  const given = normKana(input);
  if (!given) return { ok: false };
  if (kanaAlternatives(card).includes(given)) return { ok: true };
  if (card.deck === 'v' && index && !/\(/.test(card.fr)) {
    for (const f of (card._fr || frAlternatives(card))) {
      const set = index.frToKana.get(f);
      if (set && set.has(given)) return { ok: true, other: true };
    }
  }
  return { ok: false };
}

/* Corrige une réponse en français (vocabulaire). */
function checkFr(card, input, index) {
  const given = frVariants(input);
  if (!given.length) return { ok: false };
  const own = card._fr || frAlternatives(card);
  const near = (a, b) => {
    if (a === b) return true;
    if (/\d/.test(a) || /\d/.test(b)) return false;
    const len = Math.min(a.length, b.length);
    const tol = len >= 10 ? 2 : len >= 5 ? 1 : 0;
    return tol > 0 && levenshtein(a, b) <= tol;
  };
  const hit = list => list.some(a => given.some(g => near(a, g)));
  if (hit(own)) return { ok: true };
  if (index) {
    for (const k of (card._kana || kanaAlternatives(card))) {
      const set = index.kanaToFr.get(k);
      if (set && hit([...set])) return { ok: true, other: true };
    }
  }
  return { ok: false };
}

/* Corrige les particules : answers = [[..possibles..], ...], given = ['は', 'の', ...]. */
function checkParticles(card, given) {
  const per = card.answers.map((alts, i) => alts.includes((given[i] || '').trim()));
  return { ok: per.every(Boolean), per };
}

function fillTemplate(card, values) {
  let i = 0;
  return card.kana.replace(/＿/g, () => values[i++] ?? '＿');
}

if (typeof module !== 'undefined') {
  module.exports = { romajiToHira, normKana, normFr, frVariants, checkKana, checkFr, checkParticles, fillTemplate, buildIndex, frAlternatives, kanaAlternatives, isPhrase, hasLatin, kataToHira };
}
