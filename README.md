# Coral Clash

**English right under the French explanation, just scroll down** ([English](#english)).

![L'éditeur de bots à côté du récif](media/editor.png)

# Français

Quatre bots font pousser du corail sur un récif rond. Tu en programmes un en Python. Le bot dont
le corail rapporte le plus de points gagne.

## Commencer en 3 minutes

1. Ouvre le jeu : **https://arcade.ryzome.ai/@user-pjml/coral_clash**
2. Appuie sur **E** (ou sur le menu à droite) pour ouvrir l'éditeur de bots.
3. Écris le code de ton équipe et ton nom en haut, puis appuie sur **Join team**. Ton enseignant ou ton
   enseignante te donne le code.
4. Clique sur un bot dans la liste et modifie son code. Appuie sur un bouton de joueur (**N**,
   **E**, **S** ou **W**, pour West : l'ouest) pour choisir qui le joue, puis appuie sur
   **Play match**.

Le bouton **How to write a bot** de l'éditeur ouvre le même guide que cette page. Les boutons
**EN** et **FR** en haut du guide changent sa langue.

## Les règles

- 4 joueurs : Nord, Est, Sud et Ouest, numérotés **0, 1, 2 et 3**. Ils jouent dans cet ordre.
- Tout le monde a les mêmes 11 pièces de corail. À ton tour, tu poses une pièce, tournée ou
  retournée comme tu veux.
- Ta première pièce doit couvrir ta case de départ, près de ton coin du récif.
- Chaque pièce suivante doit toucher ton propre corail **coin à coin**, et **jamais côté à
  côté**. Toucher le corail des autres joueurs est permis.
- Personne ne peut couvrir une **roche**. Une **perle** donne **3 points de plus** à qui la
  couvre.
- La partie se termine quand plus personne ne peut poser de pièce.
- **Pointage :** 1 point par case couverte par ton corail, plus 3 par perle. Le plus de points
  gagne.

## Les pièces

Le nombre est la taille de la pièce : combien de cases elle couvre. Les noms des pièces restent
en anglais, comme dans le code.

```text
polyp (1)   bud (2)   rod (3)   elbow (3)   staghorn (4)   hook (4)   fan (4)
#           ##        ###       #           ####           #          ###
                                ##                         #           #
                                                           ##

wave (4)    boulder (4)   plume (5)   star (5)
 ##         ##            ##           #
##          ##            ##          ###
                          #            #
```

Les grosses pièces rapportent plus, mais elles sont plus difficiles à placer quand le récif se
remplit. Les bons bots les posent donc souvent en premier.

## Ton premier bot

Un bot est un petit programme Python. À chacun de tes tours, le jeu appelle ta fonction
`decide(state)`. Elle regarde la partie et renvoie le coup qu'elle veut jouer : un des coups de
`legal_moves(state)`.

```python
import random

NAME = "Reef Raider"     # le nom affiché à côté du récif
COLOR = "#ff7f50"        # la couleur de ton corail

def decide(state):
    moves = legal_moves(state)    # tous les coups que tu peux jouer
    return random.choice(moves)   # en choisir un au hasard
```

## Les coups

`legal_moves(state)` donne une liste de coups. Un coup, c'est une pièce, tournée d'une façon, à un
endroit. La même pièce apparaît donc plusieurs fois : une fois pour chaque façon dont elle peut
être placée.

```python
moves = legal_moves(state)
m = moves[0]
print(len(moves), m.piece, m.size, m.points, m.cells)
```

```text
45 polyp 1 1 [(2, 2)]
```

C'est le premier tour de Nord : 45 coups, et ils couvrent tous la case de départ `(2, 2)`. Plus
tard, un coup peut couvrir une perle :

```text
staghorn 4 7 [(3, 5), (4, 5), (5, 5), (6, 5)]
```

Ce staghorn couvre 4 cases et une perle : il rapporte donc 4 + 3 = 7 points.

Une case s'écrit `(x, y)` : `x` compte les colonnes à partir de la gauche, `y` compte les rangées
à partir du haut, les deux à partir de 0.

| Écris | Tu obtiens | Ce que c'est |
| --- | --- | --- |
| `m.piece` | texte | Le nom de la pièce, comme `"star"`. |
| `m.cells` | liste de `(x, y)` | Les cases que le coup couvre. |
| `m.size` | nombre | Combien de cases il couvre. |
| `m.points` | nombre | Les points qu'il rapporte : sa taille plus 3 pour chaque perle couverte. |
| `m.x`, `m.y`, `m.orientation` | nombres | Où va la pièce (coin en haut à gauche de sa boîte) et comment elle est tournée. |

## Construire ton propre coup

Tu n'es pas obligé de choisir dans `legal_moves(state)`. `make_move(state, cells)` construit le
coup qui couvre exactement les cases que tu donnes, dans n'importe quel ordre. Le jeu trouve de
quelle pièce il s'agit et comment elle est tournée.

```python
m = make_move(state, [(2, 2), (3, 2)])
print(m.piece, m.size, m.points, m.cells)
```

```text
bud 2 2 [(2, 2), (3, 2)]
```

Tu obtiens un coup normal : renvoie-le ou essaie-le avec `apply`. Si tu ne peux pas le jouer,
`make_move` donne une `ValueError` qui dit pourquoi, et ton bot passe son tour :

```text
Error: line 3: ValueError: the piece shares an edge with your own coral
```

Pour essayer autre chose au lieu de passer, attrape l'erreur avec `try` et `except`. `PIECES` donne
les cases de chaque pièce, en distances depuis `(0, 0)`. Pour tourner une pièce, utilise `(x - dy, y + dx)`
au lieu de `(x + dx, y + dy)` ; pour la retourner, utilise `(x - dx, y + dy)`.

```python
def decide(state):
    for (x, y) in growth_cells(state):
        # Le plume, avec sa première case sur (x, y).
        cells = [(x + dx, y + dy) for (dx, dy) in PIECES["plume"].cells]
        try:
            return make_move(state, cells)
        except ValueError:
            pass    # pas permis ici : essayer la case suivante
    return random.choice(legal_moves(state))
```

## Le plateau

`board(state)` donne le récif sous forme de liste de rangées : `board(state)[y][x]` te dit ce
qu'il y a sur la case `(x, y)` :

| Valeur | Signifie |
| --- | --- |
| `0`, `1`, `2`, `3` | Du corail de ce joueur (0 Nord, 1 Est, 2 Sud, 3 Ouest). |
| `None` | De l'eau libre : le corail peut pousser ici. |
| `-1` | En dehors du récif rond. |
| `-2` | Une roche : personne ne peut la couvrir. |
| `-3` | Une perle que personne n'a encore couverte : +3 points pour qui la couvre. |

```python
grid = board(state)
print(grid[7])
```

```text
[None, -2, -2, None, -3, None, -2, -2, -2, None, -3, None, -2, -2, None]
```

La rangée 7 traverse le milieu du récif : des roches, des perles et de l'eau libre.

## Distances et territoire

`distances(state)` te dit, pour chaque case, à combien de pas elle est de tes prochaines pièces :
0 sur les cases que ta prochaine pièce peut toucher (tes cases de croissance), puis 1 de plus pour
chaque pas côté à côté. C'est `None` là où ton corail ne pourra jamais aller : les cases couvertes,
les cases qui touchent ton corail côté à côté et les endroits que les autres ont fermés. Comme
`board`, c'est une liste de rangées.

```python
near = distances(state)
print(near[2][2], near[3][3])
```

```text
0 2
```

Au premier tour de Nord, sa case de départ `(2, 2)` est à 0 pas et `(3, 3)` est à 2 pas.

`territory(state)` te dit, pour chaque case, quel joueur peut y arriver en premier : celui qui a
le moins de pas à faire. C'est `None` quand personne ne peut y aller, ou quand les joueurs les plus
proches sont à égalité. Compte tes cases pour savoir quelle part du récif est à toi.

```python
owner = territory(state)
mine = sum([row.count(state.me) for row in owner])
print(mine, owner[2][2])
```

```text
36 0
```

Au départ, chaque joueur a 36 cases de territoire. Un bon coup agrandit le tien et réduit celui
des autres.

## Découvre ce que pense ton bot

1. Ajoute `print(...)` dans `decide`.
2. Appuie sur **Play match**.
3. Appuie sur **Espace** pour mettre en pause, puis sur les flèches **gauche** et **droite** pour
   reculer ou avancer d'un tour. Si les touches ne font rien, clique d'abord sur le récif.
4. Lis la **Console** sous le code. Elle montre tout ce qui a été affiché pendant le tour que tu
   vois sur le récif. Sélectionne le texte pour le copier, ou appuie sur **Copy**.

```python
def decide(state):
    moves = legal_moves(state)
    best = max([m.points for m in moves])
    print("turn", state.turn_number, "moves:", len(moves), "best:", best)
    return random.choice([m for m in moves if m.points == best])
```

```text
Turn 1 of 48 - Reef Raider (player N):
Time: 2 ms of 2 s, plus 1 ms in game functions
turn 0 moves: 45 best: 5
```

La ligne `Time` donne le temps pris par ton code, sur les 2 secondes permises, puis le temps passé dans
les fonctions du jeu (`apply`, `playout`...), qui ne compte pas dans cette limite. Le coin de chaque
joueur montre le temps total de son dernier tour et de son tour le plus lent. Ces temps changent un
peu à chaque partie et d'un ordinateur à l'autre : garde une marge.

Quand ton code contient une erreur, la Console devient rouge et te donne la ligne :

```text
Error: line 4: TypeError: object of type 'int' has no len()
```

Ce tour compte comme un tour passé. Corrige la ligne et appuie de nouveau sur **Play match**.

## Des façons de faire un meilleur bot

1. **Au hasard :** choisir n'importe quel coup permis. C'est le Drifter.
2. **Gourmand :** donner une note à chaque coup maintenant et garder le meilleur : la plus grosse
   pièce (`m.size`, le Brute) ou le plus de points avec les perles (`m.points`, le Pearl Diver).
3. **Regarder plus loin :** essayer un coup avec `apply(state, m)` et regarder la partie qu'il
   laisse : combien d'espace il te reste pour grandir (`growth_cells`), combien d'espace les
   autres perdent, lesquelles de tes pièces peuvent encore être placées (`placeable_pieces`). Le
   Grower et le Blocker fonctionnent comme ça.

   ```python
   def decide(state):
       best = None
       best_value = -1
       for m in legal_moves(state):
           after = apply(state, m)
           room = len(growth_cells(after, state.me))
           value = m.points * 3 + room
           if value > best_value:
               best = m
               best_value = value
       return best
   ```

4. **Simuler :** pour quelques bons coups, jouer le reste de la partie plusieurs fois avec
   `playout` et garder le coup qui a le meilleur pointage final en moyenne. C'est le bot Monte
   Carlo.
5. **Territoire :** jouer le coup qui te laisse le plus de territoire (voir
   [Distances et territoire](#distances-et-territoire)), en comptant aussi ses points. En moyenne,
   il bat trois Pearl Divers.

   ```python
   def decide(state):
       best = None
       best_value = -1
       for m in legal_moves(state):
           owner = territory(apply(state, m))
           mine = sum([row.count(state.me) for row in owner])
           value = m.points * 2 + mine
           if value > best_value:
               best = m
               best_value = value
       return best
   ```

## Les bots d'exemple

Six bots d'exemple viennent avec le jeu. Leur code est dans **Files** (le bouton juste au-dessus
de ce README), dans le dossier `bots`. Chaque fichier explique comment son bot réfléchit et donne
des idées à essayer (les explications dans les fichiers sont en anglais). Tu peux t'en servir
librement.

| Fichier | Bot | Son idée |
| --- | --- | --- |
| [`drifter.py`](bots/drifter.py) | Drifter | N'importe quel coup, au hasard. |
| [`brute.py`](bots/brute.py) | Brute | La plus grosse pièce qui peut être placée. |
| [`pearl_diver.py`](bots/pearl_diver.py) | Pearl Diver | Le coup qui rapporte le plus de points maintenant, perles comprises. |
| [`grower.py`](bots/grower.py) | Grower | La plus grosse pièce, là où elle laisse le plus d'espace pour grandir. |
| [`blocker.py`](bots/blocker.py) | Blocker | La taille, plus l'espace pour grandir, moins l'espace des autres. |
| [`monte_carlo.py`](bots/monte_carlo.py) | Monte Carlo | Joue le reste de la partie plusieurs fois pour tester chaque coup. |

Lequel est le meilleur point de départ? Fais-les jouer les uns contre les autres pour le
découvrir. Le Drifter, le Brute et le Pearl Diver sont déjà dans la liste des bots de l'éditeur :
ce sont les bots que ton équipe doit battre.

## Les fonctions

`player` est un numéro de joueur (0-3). Si tu ne le donnes pas, c'est le joueur dont c'est le
tour : toi.

| Écris | Tu obtiens | Ce que ça fait |
| --- | --- | --- |
| `legal_moves(state, player=None)` | liste de coups | Tous les coups que le joueur peut jouer maintenant. |
| `make_move(state, cells, player=None)` | un coup | Le coup qui couvre exactement ces cases, si le joueur peut le jouer. Sinon, une `ValueError` dit pourquoi. Voir [Construire ton propre coup](#construire-ton-propre-coup). |
| `apply(state, move)` | un nouvel état | La partie telle qu'elle serait après le coup. La vraie partie ne change pas. |
| `scores(state)` | liste de 4 nombres | Les points de chaque joueur, dans l'ordre des joueurs, comme `[5, 4, 5, 5]`. |
| `board(state)` | liste de rangées | Ce qu'il y a sur chaque case : voir [Le plateau](#le-plateau). |
| `growth_cells(state, player=None)` | liste de `(x, y)` | Les cases vides où le corail du joueur peut pousser ensuite. |
| `placeable_pieces(state, player=None)` | liste de noms | Les pièces du joueur qui peuvent encore être placées quelque part. |
| `distances(state, player=None)` | liste de rangées | À combien de pas chaque case est des prochaines pièces du joueur, ou `None`. Voir [Distances et territoire](#distances-et-territoire). |
| `territory(state)` | liste de rangées | Pour chaque case, le joueur qui peut y arriver en premier, ou `None`. |
| `playout(state, policy="biggest")` | liste de 4 nombres | Joue rapidement le reste de la partie au hasard et donne les pointages finaux. Jusqu'à 3000 appels par tour. |

## Les valeurs

| Écris | Tu obtiens | Ce que c'est |
| --- | --- | --- |
| `state.me` | nombre | Ton numéro de joueur (0-3). |
| `state.turn_number` | nombre | Combien de tours ont été joués avant celui-ci. Le premier tour de Nord est 0, son deuxième est 4. |
| `state.players` | liste de 4 joueurs | Chacun a `player`, `name`, `color`, `score` et `remaining` (les pièces pas encore posées). |
| `state.memory` | dictionnaire | Un dictionnaire que ton bot garde d'un tour à l'autre. |
| `PIECES` | dictionnaire | Chaque pièce par son nom, avec sa taille (`size`), ses `orientations` et ses cases (`cells`). |
| `ROCKS`, `PEARLS` | listes de `(x, y)` | Où sont les roches et les perles. |
| `PEARL_POINTS` | nombre | Le bonus d'une perle : 3. |
| `PASS` | | Renvoie-le pour passer ton tour. Rarement utile. |

## Les limites

- Le code de ton bot a au plus 2 secondes par tour. La Console montre le temps utilisé.
- Tu ne peux pas appeler les fonctions du jeu (`apply`, `playout`...) dans le `key=` de `max` ou
  de `sorted` : utilise une boucle `for`, comme dans les exemples.
- Les bots ne peuvent pas utiliser de fichiers, Internet ni l'horloge : les fonctions de `time`
  donnent toujours 0.
- Un bot qui plante ou qui renvoie autre chose qu'un coup permis passe son tour.

## Travailler en équipe

Les boutons de l'éditeur sont en anglais.

- **Save to team** enregistre ton code comme nouvelle version : v1, v2, v3... Toutes les versions
  sont gardées.
- **Save as team bot**, sur un bot d'exemple, crée une copie pour l'équipe avec le nom écrit dans
  la case Name.
- Si un coéquipier a enregistré pendant que tu modifiais, le jeu t'arrête pour que tu n'effaces
  pas son travail. **Load theirs** prend sa version. **Overwrite with mine** fait de la tienne la
  plus récente, et la sienne reste dans History.
- **Refresh** va chercher ce que tes coéquipiers ont enregistré.
- **History** liste les versions. Clique sur une version pour la charger. Si tu as des
  modifications non enregistrées, le jeu te le demande d'abord.

## Touches

| Touche | Fait |
| --- | --- |
| `E` | Ouvrir ou fermer l'éditeur |
| Glisser le bord gauche de l'éditeur | L'élargir ou le rétrécir (double-clic : largeur de départ) |
| `N` | Nouveau match (en dehors de l'éditeur) |
| `Espace` | Jouer ou mettre en pause |
| `Gauche`, `Droite` | Un tour en arrière ou en avant |
| `1` à `4` | Vitesse |
| `Tab` | Indenter le code dans l'éditeur |

Fais glisser pour tourner la caméra, utilise la molette pour zoomer, `T` pour la vue du dessus.

# English

Four bots grow coral on a round reef. You write one of them in Python. The bot whose coral scores
the most points wins.

## Start in 3 minutes

1. Open the game: **https://arcade.ryzome.ai/@user-pjml/coral_clash**
2. Press **E** (or the menu on the right) to open the bot editor.
3. Type your team's join code and your name at the top, then press **Join team**. Your teacher
   gives you the code.
4. Click a bot in the list and change its code. Press a player button (**N**, **E**, **S** or
   **W**) to choose who plays it, then press **Play match**.

The **How to write a bot** button in the editor opens the same guide as this page. The **EN** and
**FR** buttons at the top of the guide change its language.

## The rules

- 4 players: North, East, South and West, numbered **0, 1, 2 and 3**. They play in that order.
- Everyone has the same 11 pieces of coral. On your turn you place one piece, turned or flipped
  any way you like.
- Your first piece must cover your start cell, near your corner of the reef.
- Every next piece must touch your own coral **corner to corner**, and **never side by side**.
  Touching other players' coral is allowed.
- Nobody can cover a **rock**. A **pearl** gives **3 extra points** to whoever covers it.
- The game ends when nobody can place a piece.
- **Score:** 1 point per cell your coral covers, plus 3 per pearl. Most points wins.

## The pieces

The number is the piece's size: how many cells it covers.

```text
polyp (1)   bud (2)   rod (3)   elbow (3)   staghorn (4)   hook (4)   fan (4)
#           ##        ###       #           ####           #          ###
                                ##                         #           #
                                                           ##

wave (4)    boulder (4)   plume (5)   star (5)
 ##         ##            ##           #
##          ##            ##          ###
                          #            #
```

Big pieces score more but get harder to fit as the reef fills up, so good bots often place them
first.

## Your first bot

A bot is a small Python program. On each of your turns, the game calls your function
`decide(state)`. It looks at the game and returns the move it wants to play: one of the moves in
`legal_moves(state)`.

```python
import random

NAME = "Reef Raider"     # the name shown beside the reef
COLOR = "#ff7f50"        # the colour of your coral

def decide(state):
    moves = legal_moves(state)    # every move you can play now
    return random.choice(moves)   # pick one at random
```

## Moves

`legal_moves(state)` gives a list of moves. A move is one piece, turned one way, at one place. So
the same piece shows up many times: once for each way it fits.

```python
moves = legal_moves(state)
m = moves[0]
print(len(moves), m.piece, m.size, m.points, m.cells)
```

```text
45 polyp 1 1 [(2, 2)]
```

That is North's first turn: 45 moves, and they all cover the start cell `(2, 2)`. Later, a move
can cover a pearl:

```text
staghorn 4 7 [(3, 5), (4, 5), (5, 5), (6, 5)]
```

This staghorn covers 4 cells and one pearl, so it scores 4 + 3 = 7 points.

A cell is `(x, y)`: `x` counts columns from the left, `y` counts rows from the top, both from 0.

| Write | You get | What it is |
| --- | --- | --- |
| `m.piece` | text | The piece's name, like `"star"`. |
| `m.cells` | list of `(x, y)` | The cells the move covers. |
| `m.size` | number | How many cells it covers. |
| `m.points` | number | The points it scores: its size plus 3 for each pearl it covers. |
| `m.x`, `m.y`, `m.orientation` | numbers | Where the piece goes (top-left corner of its box) and how it is turned. |

## Build your own move

You don't have to pick from `legal_moves(state)`. `make_move(state, cells)` builds the move that
covers exactly the cells you list, in any order. The game finds which piece it is and how it is
turned.

```python
m = make_move(state, [(2, 2), (3, 2)])
print(m.piece, m.size, m.points, m.cells)
```

```text
bud 2 2 [(2, 2), (3, 2)]
```

You get a normal move: return it, or try it with `apply`. If you can't play it, `make_move` gives a
`ValueError` that says why, and your bot passes that turn:

```text
Error: line 3: ValueError: the piece shares an edge with your own coral
```

To try something else instead of passing, catch the error with `try` and `except`. `PIECES` gives
the cells of every piece, as distances from `(0, 0)`. To turn a piece, use `(x - dy, y + dx)` instead
of `(x + dx, y + dy)`; to flip it, use `(x - dx, y + dy)`.

```python
def decide(state):
    for (x, y) in growth_cells(state):
        # The plume, with its first cell on (x, y).
        cells = [(x + dx, y + dy) for (dx, dy) in PIECES["plume"].cells]
        try:
            return make_move(state, cells)
        except ValueError:
            pass    # not legal here: try the next cell
    return random.choice(legal_moves(state))
```

## The board

`board(state)` gives the reef as a list of rows, so `board(state)[y][x]` tells you what is on
cell `(x, y)`:

| Value | Means |
| --- | --- |
| `0`, `1`, `2`, `3` | Coral of that player (0 North, 1 East, 2 South, 3 West). |
| `None` | Empty water: coral can grow here. |
| `-1` | Outside the round reef. |
| `-2` | A rock: nobody can cover it. |
| `-3` | A pearl nobody has covered yet: +3 points for whoever does. |

```python
grid = board(state)
print(grid[7])
```

```text
[None, -2, -2, None, -3, None, -2, -2, -2, None, -3, None, -2, -2, None]
```

Row 7 crosses the middle of the reef: rocks, pearls and empty water.

## Distances and territory

`distances(state)` tells you, for every cell, how many steps it is from your next pieces: 0 on the
cells your next piece can touch (your growth cells), then 1 more for each step side to side. It is
`None` where your coral can never get to: covered cells, cells touching your own coral side by
side, and places the others have walled off. Like `board`, it is a list of rows.

```python
near = distances(state)
print(near[2][2], near[3][3])
```

```text
0 2
```

On North's first turn, its start cell `(2, 2)` is 0 steps away and `(3, 3)` is 2 steps away.

`territory(state)` tells you, for every cell, which player can get there first: the one with the
fewest steps. It is `None` when nobody can get there, or when the closest players tie. Count your
cells to know how much of the reef is yours to take.

```python
owner = territory(state)
mine = sum([row.count(state.me) for row in owner])
print(mine, owner[2][2])
```

```text
36 0
```

At the start every player has 36 cells of territory. A good move grows yours and shrinks the
others'.

## Find out what your bot is thinking

1. Add `print(...)` inside `decide`.
2. Press **Play match**.
3. Press **Space** to pause, then the **Left** and **Right** arrow keys to go back or forward one
   turn. If the keys do nothing, click the reef first.
4. Read the **Console** under the code. It shows everything printed on the turn you see on the
   reef. Select the text to copy it, or press **Copy**.

```python
def decide(state):
    moves = legal_moves(state)
    best = max([m.points for m in moves])
    print("turn", state.turn_number, "moves:", len(moves), "best:", best)
    return random.choice([m for m in moves if m.points == best])
```

```text
Turn 1 of 48 - Reef Raider (player N):
Time: 2 ms of 2 s, plus 1 ms in game functions
turn 0 moves: 45 best: 5
```

The `Time` line gives the time your own code took, out of the 2 seconds allowed, then the time spent
in the game functions (`apply`, `playout`...), which doesn't count towards that limit. Each player's
corner shows the total time of their last turn and of their slowest one. These times change a little
from game to game and from computer to computer, so leave some margin.

When your code has a mistake, the Console turns red and tells you the line:

```text
Error: line 4: TypeError: object of type 'int' has no len()
```

That turn counts as a pass. Fix the line and press **Play match** again.

## Ways to build a better bot

1. **Random:** pick any legal move. This is the Drifter.
2. **Greedy:** give every move a score now and keep the best: the biggest piece (`m.size`, the
   Brute) or the most points with pearls (`m.points`, the Pearl Diver).
3. **Look ahead:** try a move with `apply(state, m)` and look at the game it leaves: how much room
   you keep to grow (`growth_cells`), how much room the others lose, which of your pieces still
   fit (`placeable_pieces`). The Grower and the Blocker work like this.

   ```python
   def decide(state):
       best = None
       best_value = -1
       for m in legal_moves(state):
           after = apply(state, m)
           room = len(growth_cells(after, state.me))
           value = m.points * 3 + room
           if value > best_value:
               best = m
               best_value = value
       return best
   ```

4. **Simulate:** for a few good moves, play the rest of the game many times with `playout` and keep
   the move with the best average final score. This is the Monte Carlo bot.
5. **Territory:** play the move that leaves you the most territory (see
   [Distances and territory](#distances-and-territory)), counting its points too. On average it
   beats three Pearl Divers.

   ```python
   def decide(state):
       best = None
       best_value = -1
       for m in legal_moves(state):
           owner = territory(apply(state, m))
           mine = sum([row.count(state.me) for row in owner])
           value = m.points * 2 + mine
           if value > best_value:
               best = m
               best_value = value
       return best
   ```

## Example bots

Six example bots come with the game. Their code is in **Files** (the button just above this
README), in the `bots` folder. Every file explains how its bot thinks and gives ideas to try. You
can copy from them freely.

| File | Bot | Its idea |
| --- | --- | --- |
| [`drifter.py`](bots/drifter.py) | Drifter | Any move, at random. |
| [`brute.py`](bots/brute.py) | Brute | The biggest piece that fits. |
| [`pearl_diver.py`](bots/pearl_diver.py) | Pearl Diver | The move with the most points now, pearls included. |
| [`grower.py`](bots/grower.py) | Grower | The biggest piece, where it leaves the most room to grow. |
| [`blocker.py`](bots/blocker.py) | Blocker | Size, plus room to grow, minus the others' room. |
| [`monte_carlo.py`](bots/monte_carlo.py) | Monte Carlo | Plays the rest of the game many times to test each move. |

Which one is the best place to start? Try them against each other and find out. The Drifter, Brute
and Pearl Diver are already in the editor's bot list: they are the bots your team has to beat.

## Functions

`player` is a player number (0-3). Leave it out to mean the player whose turn it is: you.

| Write | You get | What it does |
| --- | --- | --- |
| `legal_moves(state, player=None)` | list of moves | Every move the player can play now. |
| `make_move(state, cells, player=None)` | a move | The move that covers exactly these cells, if the player can play it. If not, a `ValueError` says why. See [Build your own move](#build-your-own-move). |
| `apply(state, move)` | a new state | The game as it would be after the move. The real game does not change. |
| `scores(state)` | list of 4 numbers | Every player's points, in player order, like `[5, 4, 5, 5]`. |
| `board(state)` | list of rows | What is on every cell: see [The board](#the-board). |
| `growth_cells(state, player=None)` | list of `(x, y)` | Empty cells where the player's coral can grow next. |
| `placeable_pieces(state, player=None)` | list of names | The player's pieces that still fit somewhere. |
| `distances(state, player=None)` | list of rows | How many steps every cell is from the player's next pieces, or `None`. See [Distances and territory](#distances-and-territory). |
| `territory(state)` | list of rows | For every cell, the player who can get there first, or `None`. |
| `playout(state, policy="biggest")` | list of 4 numbers | Plays the rest of the game quickly at random and gives the final scores. Up to 3000 calls per turn. |

## Values

| Write | You get | What it is |
| --- | --- | --- |
| `state.me` | number | Your player number (0-3). |
| `state.turn_number` | number | How many turns were played before this one. North's first turn is 0, its second is 4. |
| `state.players` | list of 4 players | Each has `player`, `name`, `color`, `score` and `remaining` (pieces not placed yet). |
| `state.memory` | dict | A dictionary your bot keeps from one turn to the next. |
| `PIECES` | dict | Every piece by name, with its `size`, `orientations` and `cells`. |
| `ROCKS`, `PEARLS` | lists of `(x, y)` | Where the rocks and pearls are. |
| `PEARL_POINTS` | number | The bonus for a pearl: 3. |
| `PASS` | | Return it to skip your turn. Rarely useful. |

## Limits

- Your bot's code has up to 2 seconds per turn. The Console shows the time it used.
- You can't call the game functions (`apply`, `playout`...) inside the `key=` of `max` or
  `sorted`: use a `for` loop, like in the examples.
- Bots can't use files, the internet or the clock: the functions in `time` always give 0.
- A bot that crashes or returns something that is not a legal move passes that turn.

## Working as a team

- **Save to team** saves your code as a new version: v1, v2, v3... Every version is kept.
- **Save as team bot**, on an example bot, makes a team copy with the name in the Name box.
- If a teammate saved while you were editing, the game stops you so you don't erase their work.
  **Load theirs** takes their version. **Overwrite with mine** makes yours the latest, and theirs
  stays in History.
- **Refresh** gets your teammates' saves.
- **History** lists the versions. Click one to load it. If you have unsaved changes, the game asks
  first.

## Keys

| Key | Does |
| --- | --- |
| `E` | Open or close the editor |
| Drag the editor's left edge | Make it wider or thinner (double-click: back to normal) |
| `N` | New match (outside the editor) |
| `Space` | Play or pause |
| `Left`, `Right` | One turn back or forward |
| `1` to `4` | Speed |
| `Tab` | Indent code in the editor |

Drag to turn the camera, scroll to zoom, `T` for the view from above.

---

Organizers: see [docs/ORGANIZERS.md](docs/ORGANIZERS.md). Working on the game itself: see
[docs/DEVELOPMENT.md](docs/DEVELOPMENT.md).
