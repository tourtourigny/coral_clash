use super::Block::{self, Code, Heading, Item, Output, Paragraph, Pieces};

pub(super) const PAGES: &[Block] = &[
    Heading("Ton premier bot"),
    Paragraph(
        "Un bot est un petit programme Python. À chacun de tes tours, le jeu appelle ta \
         fonction decide(state). Elle regarde la partie et renvoie le coup qu'elle veut jouer : \
         un des coups de legal_moves(state).",
    ),
    Code(
        "import random\n\n\
         NAME = \"Reef Raider\"     # le nom affiché à côté du récif\n\
         COLOR = \"#ff7f50\"        # la couleur de ton corail\n\n\
         def decide(state):\n    \
         moves = legal_moves(state)    # tous les coups que tu peux jouer\n    \
         return random.choice(moves)   # en choisir un au hasard",
    ),
    Paragraph(
        "Pour l'essayer : modifie le code, appuie sur un bouton de joueur (N, E, S ou W, pour \
         West : l'ouest) pour choisir qui le joue, puis appuie sur Play match.",
    ),
    Heading("Les règles en bref"),
    Paragraph(
        "- 4 joueurs : Nord, Est, Sud et Ouest, numérotés 0, 1, 2 et 3. Ils jouent dans cet \
         ordre.\n\
         - Tout le monde a les mêmes 11 pièces de corail. À ton tour, tu poses une pièce, \
         tournée ou retournée comme tu veux.\n\
         - Ta première pièce doit couvrir ta case de départ, près de ton coin du récif.\n\
         - Chaque pièce suivante doit toucher ton propre corail coin à coin, et jamais côté à \
         côté. Toucher le corail des autres joueurs est permis.\n\
         - Personne ne peut couvrir une roche. Une perle donne 3 points de plus à qui la \
         couvre.\n\
         - La partie se termine quand plus personne ne peut poser de pièce.\n\
         - Pointage : 1 point par case couverte par ton corail, plus 3 par perle. Le plus de \
         points gagne.",
    ),
    Heading("Les pièces"),
    Pieces,
    Paragraph(
        "Les grosses pièces rapportent plus, mais elles sont plus difficiles à placer quand le \
         récif se remplit. Les bons bots les posent donc souvent en premier.",
    ),
    Heading("Les coups"),
    Paragraph(
        "legal_moves(state) donne une liste de coups. Un coup, c'est une pièce, tournée d'une \
         façon, à un endroit. La même pièce apparaît donc plusieurs fois : une fois pour chaque \
         façon dont elle peut être placée.",
    ),
    Code(
        "moves = legal_moves(state)\nm = moves[0]\n\
         print(len(moves), m.piece, m.size, m.points, m.cells)",
    ),
    Output("45 polyp 1 1 [(2, 2)]"),
    Paragraph(
        "C'est le premier tour de Nord : 45 coups, et ils couvrent tous la case de départ \
         (2, 2). Plus tard, un coup peut couvrir une perle :",
    ),
    Code("print(m.piece, m.size, m.points, m.cells)"),
    Output("staghorn 4 7 [(3, 5), (4, 5), (5, 5), (6, 5)]"),
    Paragraph(
        "Ce staghorn couvre 4 cases et une perle : il rapporte donc 4 + 3 = 7 points. Une case \
         s'écrit (x, y) : x compte les colonnes à partir de la gauche, y compte les rangées à \
         partir du haut, les deux à partir de 0.",
    ),
    Item("m.piece", "texte", "Le nom de la pièce, comme \"star\"."),
    Item(
        "m.cells",
        "liste de (x, y)",
        "Les cases que le coup couvre.",
    ),
    Item("m.size", "nombre", "Combien de cases il couvre."),
    Item(
        "m.points",
        "nombre",
        "Les points qu'il rapporte : sa taille plus 3 pour chaque perle couverte.",
    ),
    Item(
        "m.x, m.y, m.orientation",
        "nombres",
        "Où va la pièce (le coin en haut à gauche de sa boîte) et comment elle est tournée.",
    ),
    Heading("Construire ton propre coup"),
    Paragraph(
        "Tu n'es pas obligé de choisir dans legal_moves(state). make_move(state, cells) \
         construit le coup qui couvre exactement les cases que tu donnes, dans n'importe quel \
         ordre. Le jeu trouve de quelle pièce il s'agit et comment elle est tournée.",
    ),
    Code(
        "m = make_move(state, [(2, 2), (3, 2)])\n\
         print(m.piece, m.size, m.points, m.cells)",
    ),
    Output("bud 2 2 [(2, 2), (3, 2)]"),
    Paragraph(
        "Tu obtiens un coup normal : renvoie-le ou essaie-le avec apply. Si tu ne peux pas le \
         jouer, make_move donne une ValueError qui dit pourquoi, et ton bot passe son tour :",
    ),
    Output("Error: line 3: ValueError: the piece shares an edge with your own coral"),
    Paragraph(
        "Pour essayer autre chose au lieu de passer, attrape l'erreur avec try et except. \
         PIECES donne les cases de chaque pièce, en distances depuis (0, 0). Pour tourner une pièce, \
         utilise (x - dy, y + dx) au lieu de (x + dx, y + dy) ; pour la retourner, utilise (x \
         - dx, y + dy).",
    ),
    Code(
        "def decide(state):\n    \
         for (x, y) in growth_cells(state):\n        \
         # Le plume, avec sa première case sur (x, y).\n        \
         cells = [(x + dx, y + dy) for (dx, dy) in PIECES[\"plume\"].cells]\n        \
         try:\n            \
         return make_move(state, cells)\n        \
         except ValueError:\n            \
         pass    # pas permis ici : essayer la case suivante\n    \
         return random.choice(legal_moves(state))",
    ),
    Heading("Le plateau"),
    Paragraph(
        "board(state) donne le récif sous forme de liste de rangées : board(state)[y][x] te dit \
         ce qu'il y a sur la case (x, y) :",
    ),
    Item(
        "0, 1, 2, 3",
        "",
        "Du corail de ce joueur (0 Nord, 1 Est, 2 Sud, 3 Ouest).",
    ),
    Item("None", "", "De l'eau libre : le corail peut pousser ici."),
    Item("-1", "", "En dehors du récif rond."),
    Item("-2", "", "Une roche : personne ne peut la couvrir."),
    Item(
        "-3",
        "",
        "Une perle que personne n'a encore couverte : +3 points pour qui la couvre.",
    ),
    Code("grid = board(state)\nprint(grid[7])"),
    Output("[None, -2, -2, None, -3, None, -2, -2, -2, None, -3, None, -2, -2, None]"),
    Paragraph(
        "La rangée 7 traverse le milieu du récif : des roches, des perles et de l'eau libre.",
    ),
    Heading("Distances et territoire"),
    Paragraph(
        "distances(state) te dit, pour chaque case, à combien de pas elle est de tes prochaines pièces : 0 sur les cases que ta prochaine pièce peut toucher (tes cases de croissance), puis 1 de plus pour chaque pas côté à côté. C'est None là où ton corail ne pourra jamais aller : les cases couvertes, les cases qui touchent ton corail côté à côté et les endroits que les autres ont fermés. Comme board, c'est une liste de rangées.",
    ),
    Code(
        "near = distances(state)\n\
         print(near[2][2], near[3][3])",
    ),
    Output("0 2"),
    Paragraph(
        "Au premier tour de Nord, sa case de départ (2, 2) est à 0 pas et (3, 3) est à 2 pas.",
    ),
    Paragraph(
        "territory(state) te dit, pour chaque case, quel joueur peut y arriver en premier : celui qui a le moins de pas à faire. C'est None quand personne ne peut y aller, ou quand les joueurs les plus proches sont à égalité. Compte tes cases pour savoir quelle part du récif est à toi.",
    ),
    Code(
        "owner = territory(state)\n\
         mine = sum([row.count(state.me) for row in owner])\n\
         print(mine, owner[2][2])",
    ),
    Output("36 0"),
    Paragraph(
        "Au départ, chaque joueur a 36 cases de territoire. Un bon coup agrandit le tien et réduit celui des autres.",
    ),
    Heading("Découvre ce que pense ton bot"),
    Paragraph(
        "1. Ajoute print(...) dans decide.\n\
         2. Appuie sur Play match.\n\
         3. Appuie sur Espace pour mettre en pause, puis sur les flèches gauche et droite pour \
         reculer ou avancer d'un tour. Si les touches ne font rien, clique d'abord sur le récif.\n\
         4. Lis la Console sous le code. Elle montre tout ce qui a été affiché pendant le tour \
         que tu vois sur le récif. Sélectionne le texte pour le copier, ou appuie sur Copy.",
    ),
    Code(
        "def decide(state):\n    moves = legal_moves(state)\n    \
         best = max([m.points for m in moves])\n    \
         print(\"turn\", state.turn_number, \"moves:\", len(moves), \"best:\", best)\n    \
         return random.choice([m for m in moves if m.points == best])",
    ),
    Output(
        "Turn 1 of 48 - Reef Raider (player N):\nTime: 2 ms of 2 s, plus 1 ms in game functions\n\
         turn 0 moves: 45 best: 5",
    ),
    Paragraph(
        "La ligne Time donne le temps pris par ton code, sur les 2 secondes permises, puis le \
         temps passé dans les fonctions du jeu (apply, playout...), qui ne compte pas dans cette \
         limite. Le coin de chaque joueur montre le temps total de son dernier tour et de son \
         tour le plus lent. Ces temps changent un peu à chaque partie et d'un ordinateur à \
         l'autre : garde une marge.",
    ),
    Paragraph(
        "(Le nombre de tours dépend de la partie.) Quand ton code contient une erreur, la \
         Console devient rouge et te donne la ligne :",
    ),
    Output("Error: line 4: TypeError: object of type 'int' has no len()"),
    Paragraph(
        "Ce tour compte comme un tour passé. Corrige la ligne 4 et appuie de nouveau sur Play \
         match. Si le code ne peut pas du tout s'exécuter, le match ne commence pas et la \
         Console dit pourquoi.",
    ),
    Heading("Des façons de faire un meilleur bot"),
    Item(
        "1. Au hasard",
        "",
        "Choisir n'importe quel coup permis : random.choice(legal_moves(state)). C'est le \
         Drifter.",
    ),
    Item(
        "2. Gourmand",
        "",
        "Donner une note à chaque coup maintenant et garder le meilleur : la plus grosse pièce \
         (m.size, le Brute) ou le plus de points avec les perles (m.points, le Pearl Diver).",
    ),
    Code(
        "def decide(state):\n    moves = legal_moves(state)\n    \
         best = max([m.points for m in moves])\n    \
         return random.choice([m for m in moves if m.points == best])",
    ),
    Item(
        "3. Regarder plus loin",
        "",
        "Essayer un coup avec apply(state, m) et regarder la partie qu'il laisse : combien \
         d'espace il te reste pour grandir (growth_cells), combien d'espace les autres perdent, \
         lesquelles de tes pièces peuvent encore être placées (placeable_pieces). apply est \
         rapide, tu peux donc essayer tous les coups. Le Grower et le Blocker fonctionnent \
         comme ça.",
    ),
    Code(
        "def decide(state):\n    \
         best = None\n    \
         best_value = -1\n    \
         for m in legal_moves(state):\n        \
         after = apply(state, m)\n        \
         room = len(growth_cells(after, state.me))\n        \
         value = m.points * 3 + room\n        \
         if value > best_value:\n            \
         best = m\n            \
         best_value = value\n    \
         return best",
    ),
    Item(
        "4. Simuler",
        "",
        "Pour quelques bons coups, jouer le reste de la partie plusieurs fois avec playout et \
         garder le coup qui a le meilleur pointage final en moyenne. C'est le bot Monte Carlo.",
    ),
    Code(
        "def decide(state):\n    \
         moves = sorted(legal_moves(state), key=lambda m: -m.points)[:6]\n    \
         best = None\n    \
         best_average = -1\n    \
         for m in moves:\n        \
         after = apply(state, m)\n        \
         total = 0\n        \
         for _ in range(20):\n            \
         total += playout(after)[state.me]\n        \
         average = total / 20\n        \
         if average > best_average:\n            \
         best = m\n            \
         best_average = average\n    \
         return best",
    ),
    Item(
        "5. Territoire",
        "",
        "Jouer le coup qui te laisse le plus de territoire, en comptant aussi ses points. En moyenne, il bat trois Pearl Divers.",
    ),
    Code(
        "def decide(state):\n    \
         best = None\n    \
         best_value = -1\n    \
         for m in legal_moves(state):\n        \
         owner = territory(apply(state, m))\n        \
         mine = sum([row.count(state.me) for row in owner])\n        \
         value = m.points * 2 + mine\n        \
         if value > best_value:\n            \
         best = m\n            \
         best_value = value\n    \
         return best",
    ),
    Heading("Les bots d'exemple"),
    Paragraph(
        "Six bots d'exemple viennent avec le jeu : Drifter, Brute, Pearl Diver, Grower, Blocker \
         et Monte Carlo. Leur code, avec des explications, est dans le dossier bots des Files du \
         jeu : sur la page du jeu dans l'Arcade, appuie sur Files juste au-dessus de la \
         description. Copie ce que tu veux dans ton propre bot, puis fais-les jouer les uns \
         contre les autres pour trouver le meilleur point de départ. Le Drifter, le Brute et le \
         Pearl Diver sont dans la liste des bots : ce sont les bots que ton équipe doit battre.",
    ),
    Heading("Les fonctions"),
    Paragraph(
        "player est un numéro de joueur (0-3). Si tu ne le donnes pas, c'est le joueur dont \
         c'est le tour : toi.",
    ),
    Item(
        "legal_moves(state, player=None)",
        "liste de coups",
        "Tous les coups que le joueur peut jouer maintenant.\nlen(legal_moves(state))  ->  45",
    ),
    Item(
        "make_move(state, cells, player=None)",
        "un coup",
        "Le coup qui couvre exactement ces cases, si le joueur peut le jouer. Sinon, une ValueError dit pourquoi.\nmake_move(state, [(2, 2)]).piece  ->  polyp",
    ),
    Item(
        "apply(state, move)",
        "un nouvel état",
        "La partie telle qu'elle serait après le coup. La vraie partie ne change pas : tu peux \
         essayer autant de coups que tu veux.\nscores(apply(state, m))  ->  [1, 0, 0, 0]",
    ),
    Item(
        "scores(state)",
        "liste de 4 nombres",
        "Les points de chaque joueur, dans l'ordre des joueurs.\nscores(state)  ->  [5, 4, 5, 5]",
    ),
    Item(
        "board(state)",
        "liste de rangées",
        "Ce qu'il y a sur chaque case : voir Le plateau plus haut.\nboard(state)[0][0]  ->  -1",
    ),
    Item(
        "growth_cells(state, player=None)",
        "liste de (x, y)",
        "Les cases vides où le corail du joueur peut pousser ensuite. Plus de cases, c'est plus \
         d'espace.\nlen(growth_cells(state))  ->  3",
    ),
    Item(
        "placeable_pieces(state, player=None)",
        "liste de noms",
        "Les pièces du joueur qui peuvent encore être placées quelque part.\n\
         placeable_pieces(state)  ->  ['polyp', 'bud', 'rod', ...]",
    ),
    Item(
        "distances(state, player=None)",
        "liste de rangées",
        "À combien de pas chaque case est des prochaines pièces du joueur ; None là où son corail ne peut pas aller. Voir Distances et territoire plus haut.\ndistances(state)[2][2]  ->  0",
    ),
    Item(
        "territory(state)",
        "liste de rangées",
        "Pour chaque case, le joueur qui peut y arriver en premier, ou None.\nterritory(state)[2][2]  ->  0",
    ),
    Item(
        "playout(state, policy=\"biggest\")",
        "liste de 4 nombres",
        "Joue rapidement le reste de la partie au hasard et donne les pointages finaux. Chaque \
         appel joue une partie différente ; tu peux l'appeler jusqu'à 3000 fois par tour. Avec \
         policy=\"random\", les joueurs choisissent n'importe quel coup au lieu d'un gros.\n\
         playout(state)  ->  [43, 34, 29, 34]",
    ),
    Heading("Les valeurs"),
    Item("state.me", "nombre", "Ton numéro de joueur (0-3)."),
    Item(
        "state.turn_number",
        "nombre",
        "Combien de tours ont été joués avant celui-ci. Le premier tour de Nord est 0, son \
         deuxième est 4.",
    ),
    Item(
        "state.players",
        "liste de 4 joueurs",
        "Chaque joueur a player (son numéro), name, color, score et remaining (les noms des \
         pièces qu'il n'a pas encore posées).\n\
         state.players[0].remaining  ->  ['polyp', 'bud', 'rod', ...]",
    ),
    Item(
        "state.memory",
        "dictionnaire",
        "Un dictionnaire que ton bot garde d'un tour à l'autre, pour des plans ou des notes.",
    ),
    Item(
        "PIECES",
        "dictionnaire",
        "Chaque pièce par son nom, avec sa taille (size), ses orientations (le nombre de façons \
         de la tourner) et ses cases (cells).\nPIECES[\"elbow\"].size  ->  3",
    ),
    Item(
        "ROCKS, PEARLS",
        "listes de (x, y)",
        "Où sont les roches et les perles.\nPEARLS[0]  ->  (4, 7)",
    ),
    Item("PEARL_POINTS", "nombre", "Le bonus d'une perle : 3."),
    Item(
        "PASS",
        "",
        "Renvoie-le pour passer ton tour. Rarement utile.",
    ),
    Heading("Les limites"),
    Paragraph(
        "Le code de ton bot a au plus 2 secondes par tour. Tu ne peux pas appeler les fonctions du \
         jeu (apply, playout...) dans le key= de max ou de sorted : utilise une boucle for, \
         comme dans les exemples. Les bots ne peuvent pas utiliser de \
         fichiers, Internet ni l'horloge : les fonctions de time donnent toujours 0. \
         random donne les mêmes nombres quand une partie est rejouée. Un bot qui plante ou qui renvoie autre chose qu'un coup permis passe son tour.",
    ),
];
