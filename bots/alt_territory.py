# Cartographer - territory
#
# Thinks about space instead of moves. For every empty cell it measures how many steps each player
# needs to reach it (spreading through empty cells from that player's growth cells); the cells it
# reaches strictly first are its territory. It picks the move that covers the most now while
# claiming more open water than its opponents.

NAME = "Cartographer"
COLOR = "#2e8b57"

CANDIDATES = 12
SIZE_WEIGHT = 3.0
TERRITORY_WEIGHT = 1.0
OPPONENT_WEIGHT = 0.5


def territory(after):
    """How many empty cells each player reaches strictly before everyone else."""
    grid = board(after)
    width = len(grid)
    best = {}
    owner = {}
    for player in range(4):
        frontier = list(growth_cells(after, player))
        seen = {}
        for cell in frontier:
            seen[cell] = True
        steps = 0
        while frontier:
            next_frontier = []
            for cell in frontier:
                distance = best.get(cell, 1000)
                if steps < distance:
                    best[cell] = steps
                    owner[cell] = player
                elif steps == distance and owner.get(cell) != player:
                    owner[cell] = -1
                x, y = cell
                for (nx, ny) in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                    if 0 <= nx < width and 0 <= ny < width and grid[ny][nx] in (None, -3):
                        if (nx, ny) not in seen:
                            seen[(nx, ny)] = True
                            next_frontier.append((nx, ny))
            frontier = next_frontier
            steps += 1
    counts = [0, 0, 0, 0]
    for cell in owner:
        if owner[cell] >= 0:
            counts[owner[cell]] += 1
    return counts


def decide(state):
    me = state.me
    ranked = []
    for move in legal_moves(state):
        after = apply(state, move)
        ranked.append((4 * move.size + len(growth_cells(after, me)), move, after))
    ranked.sort(key=lambda entry: -entry[0])

    best = ranked[0][1]
    best_value = -1000.0
    for (_, move, after) in ranked[:CANDIDATES]:
        counts = territory(after)
        others = (sum(counts) - counts[me]) / 3.0
        value = (
            SIZE_WEIGHT * move.size
            + TERRITORY_WEIGHT * counts[me]
            - OPPONENT_WEIGHT * others
        )
        if value > best_value:
            best = move
            best_value = value
    return best
