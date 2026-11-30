# Projet : Kado — cartes de révision de japonais, en Rust, pour iPhone

Tu vas construire **Kado**, une application de cartes de révision façon Anki pour iPhone, écrite en Rust. Elle sert à réviser mon cours de japonais (LV2, 1re année, leçons 1 à 20). Elle est entièrement hors ligne et gratuite, sans compte et sans App Store payant.

**Priorité absolue : avoir l'appli qui tourne sur mon iPhone le plus vite possible.** Ne me soumets pas de plan, ne t'arrête pas pour me faire valider et ne fais pas de compte rendu à chaque étape. Choisis l'option la plus simple qui marche, puis enchaîne jusqu'à l'installation sur l'iPhone. La relecture, l'optimisation, les tests poussés et la documentation viendront dans un second temps : je te le demanderai.

## Fichiers fournis (dans ce dossier)

- `cards.json` : les 1 324 cartes, déjà vérifiées. **Ne les retape pas et ne les modifie pas** : embarque ce fichier dans l'appli (`include_str!` ou équivalent).
- `reference_logic.js` : la logique de correction d'une version web qui fonctionne déjà (conversion rōmaji → kana, normalisation, tolérance aux fautes). C'est la **référence de comportement** : porte-la en Rust avec le même résultat, cas par cas.

## Contraintes

- **Tout en Rust.** Si l'iPhone impose une fine couche native (point d'entrée, signature, accès au clavier), garde-la minimale et sans logique métier.
- **Même chaîne de build et d'installation que mon projet Onde** (lecteur de musique en Rust, qui tourne déjà sur mon iPhone). Demande-moi où se trouve Onde, lis comment il est compilé, signé et installé, et reprends exactement la même méthode. Ne propose pas d'abonnement Apple Developer payant.
- Pas de réseau. Ne passe pas de temps à optimiser la RAM ou les performances pour l'instant.
- Sépare simplement le cœur (données, correction, répétition espacée, sauvegarde) de l'interface, pour pouvoir le tester plus tard. Pas besoin de plus d'architecture.

## Les données (`cards.json`)

```json
{ "lessons": [[0, "Intro", "Expressions, salutations"], [1, "1–3", "Écriture, famille"], [4.5, "4.5", "Pays + の / じん"], ...],
  "cards": [ { "id": "...", "deck": "v", "Ls": [8, 10], "fr": "...", "frHidden": "...", "kana": "...", "kanji": "...", "note": "...",
               "form": "", "base": "", "alts": [], "answers": null, "filled": "" }, ... ] }
```

- `lessons` : `[numéro, étiquette courte, titre]`. Le numéro peut valoir 4.5.
- `id` : identifiant stable. C'est la clé de la progression : ne le régénère jamais.
- `Ls` : leçons où la carte apparaît. La première est sa leçon principale.
- `deck` :
  - `v` vocabulaire (594), dans les deux sens.
  - `s` phrases (321), dans les deux sens.
  - `p` particules (47), phrases à trous. `kana` contient un `＿` par trou. `answers` donne une liste de réponses possibles par trou, par exemple `[["へ","に"],["で"]]`. `filled` est la phrase complète.
  - `c` conjugaison (362), uniquement français → japonais. `fr` est le mot, `form` la forme demandée (ex. « passé négatif poli »), `base` la forme de départ, `kana` la réponse.
- Dans `kana`, `／` sépare plusieurs réponses justes (ex. `しろ／ホワイト`).
- `alts` : autres réponses acceptées pour une phrase.
- `frHidden` : autres réponses françaises acceptées, séparées par des virgules, jamais affichées (ex. « 1h » pour « 1 heure »).
- `kanji` et `note` s'affichent au dos de la carte quand ils ne sont pas vides.

## Ce que l'appli doit faire

### Accueil
- Compteurs : cartes **à revoir**, **nouvelles**, **acquises**, pour la sélection en cours.
- Choix des paquets (Vocabulaire, Phrases, Particules, Conjugaison), plusieurs à la fois, avec le nombre de cartes de chacun.
- Choix des leçons, plusieurs à la fois, avec les raccourcis « Toutes », « Jusqu'à la 8 » et « Aucune ». Chaque leçon affiche une petite barre de progression (cartes vues et cartes acquises).
- Sens : « FR → かな », « かな → FR » ou « Les deux ». Les particules et la conjugaison vont toujours vers le japonais.
- Mode de réponse : **Écrire** (réponse tapée et corrigée) ou **Retourner la carte** (je retourne et je m'évalue).
- Longueur de série (10, 20 ou 40 cartes) et ordre des nouvelles cartes (leçon par leçon, ou mélangées).
- Les réglages et la progression sont enregistrés à chaque réponse, dans un fichier local du bac à sable de l'appli. Pas d'iCloud, pas de compte.
- Un bouton « Remettre la progression à zéro », avec une confirmation.

### Une carte
- En haut : bouton quitter, barre de progression, compteur « 7 / 20 ».
- Sur la carte : leçon et paquet, consigne (« Écris en kana », « Traduis en français », « Conjugue », « Complète avec les particules »), puis la question en grand.
- **Mode Écrire** : un champ texte, un aperçu en direct de la conversion rōmaji → hiragana, et les boutons « Je ne sais pas » et « Vérifier ». La touche Entrée valide, puis passe à la carte suivante.
- **Particules** : une rangée de pastilles `は が を に へ で と も の から まで より`. Toucher une pastille remplit le trou en cours et passe au suivant ; toucher un trou le vide. Chaque trou est corrigé séparément.
- **Phrases dans le sens かな → FR** : toujours en auto-évaluation (pas de correction automatique d'une traduction libre).
- **Retour après correction** : verdict (Juste / Raté / « Juste, autre réponse possible »), bonne réponse en grand, kanji et note, ma réponse barrée si elle est fausse. Les boutons sont « Suivante » et, en cas de raté, « J'avais juste » (qui compte la réponse bonne).
- **Auto-évaluation** : « Voir la réponse », puis « À revoir » ou « Je savais ».
- **Rōmaji au dos** : un réglage, activé par défaut, affiche la lecture en rōmaji (Hepburn) sous chaque réponse en kana. Je lis encore les kana lentement. Il faut donc écrire aussi la conversion kana → rōmaji (voyelles longues en ō, ū ; petit っ doublant la consonne ; は particule laissée « ha »). Ajoute-lui des tests.

### Bilan de série
- Score sous forme de cercle, avec une phrase courte.
- Liste des cartes ratées (français et japonais).
- Boutons « Refaire les ratées », « Nouvelle série » et « Retour à l'accueil ».

### Répétition espacée
Reprends le système de la version web : 6 boîtes, révision après **0, 1, 2, 4, 8 et 16 jours**. Une bonne réponse fait monter d'une boîte, une erreur renvoie à la boîte 0. Une carte ratée revient aussi environ trois cartes plus loin dans la même série, sans compter dans le score. Chaque sens d'une carte a sa propre progression : clé = `id` + `f` (français → japonais) ou `k` (japonais → français).
Pour composer une série : d'abord les cartes dues, les plus en retard en premier, jusqu'à environ 60 % de la série. On complète ensuite avec des nouvelles cartes en alternant les paquets choisis. S'il en manque encore, on prend les cartes qui ne sont pas encore dues.

## Correction des réponses (porter `reference_logic.js`)

- **Rōmaji → kana** à la volée, comme un clavier japonais : `ha`→は, `wo`→を, consonne doublée→っ, `nn` / `n'`→ん, `-`→ー, `shi chi tsu fu ji`, yōon (`kya sho ju`…), macrons ā ī ū ē ō acceptés.
- **Normalisation kana** : katakana ramené en hiragana, ー remplacé par la voyelle précédente, ponctuation et espaces ignorés. Plusieurs écritures sont tenues pour équivalentes : `じゃありません` = `ではありません`, `わたしは` en tête est facultatif, et `にいきます` = `へいきます` (idem pour かえります).
- **Normalisation français** : casse, accents, ponctuation et contenu entre parenthèses ignorés. On essaie la réponse telle quelle et aussi sans article ni « se » ni « être » en tête. La parenthèse d'une question est une consigne, pas une réponse attendue. Chaque morceau séparé par des virgules est une réponse valide, sauf quand le français est une phrase (il finit par `.`, `?` ou `!`). Les réponses de `frHidden` sont acceptées aussi.
- **Tolérance aux fautes en français** : distance de Levenshtein de 1 à partir de 5 lettres, de 2 à partir de 10 lettres, aucune tolérance si un chiffre est en jeu.
- **Synonymes du cours** : si ma réponse est le mot d'une *autre* carte de vocabulaire qui a le même sens, elle est acceptée avec le verdict « Juste, autre réponse possible ». Exception : si la question précise quelque chose entre parenthèses (ex. « ami (formel) »), seule la réponse de la carte est acceptée.

### Cas de référence (pour plus tard)
Ne les mets pas en place maintenant : ils serviront à la phase de vérification. Garde-les en tête pour que la correction se comporte comme ça.
```
romaji→kana : "watashi ha gakusei desu" → "わたし は がくせい です" ; "toukyou" → "とうきょう" ; "kitte" → "きって"
  "konnichiha" → "こんにちは" ; "benkyoushimasu" → "べんきょうします" ; "ko-hi-" → "こーひー" ; "ocha" → "おちゃ"
  "matchi" → "まっち" ; "jugyou" → "じゅぎょう" ; "sen'mon" et "senmon" → "せんもん" ; "hon" → "ほん" ; "ryuugakusei" → "りゅうがくせい"
normKana : "コーヒー" = "こーひー" ; "enjinia" → "えんじにあ" ; "わたしは がっこうに いきます。" = "がっこうへいきます"
  "べんごしじゃありません" = "べんごしではありません"
normFr : "L'Université" → "universite" ; "se lever" → "lever" ; "petit-déjeuner" → "petit dejeuner" ; "là-bas" → "la bas"
carte « ami (formel) » + "ともだち" → faux ; carte « toilettes » + "おてあらい" → juste (autre réponse)
carte « Français (une personne) » + "フランスご" → faux ; carte « là-bas (loin de nous deux) » + "la bas" → juste
carte « lequel (des deux) » + "où" → juste (autre réponse) ; « être grand (de taille) » + "grand" → juste
« se lever, se réveiller » + "se reveiller" → juste ; « université » + "universitée" → juste
« 1 heure (à l'horloge) » + "1h" → juste ; « 2 heures (à l'horloge) » + "3 heures" → faux ; + "heure" → faux
« chien » + "chat" → faux ; « mon père » + "père" → faux
Contrôle global : pour chaque carte, sa propre réponse (chaque variante séparée par ／) doit être jugée juste.
```

## Style
- Esprit **cahier d'écolier japonais** : carte sur papier quadrillé clair (genkō-yōshi), encre indigo, et un **tampon rouge** pour le verdict (◯ pour juste, ✕ encré pour raté), avec une courte animation de tampon.
- Police japonaise lisible (Hiragino sur iOS), grande taille pour les kana. Mode sombre qui suit le réglage du téléphone.
- Gros boutons accessibles au pouce, en bas de l'écran. Respect des zones sûres (encoche, barre d'accueil).
- Interface entièrement en français.

## Ordre de travail
1. Va directement à la version iPhone, avec la méthode de build et d'installation d'Onde. Pas d'interface PC intermédiaire.
2. Commence par le minimum utilisable : accueil (paquets, leçons, sens, mode), cartes en mode Écrire et Retourner, particules, bilan, sauvegarde locale. Le style, les animations et le rōmaji au dos viennent juste après, si ça ne retarde pas l'installation.
3. Installe l'appli sur mon iPhone et vérifie seulement qu'elle se lance, qu'on peut taper une réponse et que la progression reste après fermeture.

Quand c'est installé, dis-moi en deux ou trois lignes ce qui marche et ce qui manque. Si tu bloques (signature iOS, clavier), dis-moi précisément le problème avant de changer d'approche.
