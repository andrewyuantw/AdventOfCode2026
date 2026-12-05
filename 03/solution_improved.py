"""Day 3: Foggy Forest - a faster take on solution.py (written by Claude).

Main ideas:
  1. Each tree is stored as a single int, `row * STRIDE + col`, in a set.
     Hashing an int is much cheaper than building and hashing a string
     like "12.34". STRIDE is much larger than the grid width, so an
     off-grid column can't land on a real tree. A column that goes
     negative ends up in the unused padding of the previous row, so
     we never need bounds checks.
  2. Part 1 is the special case of part 2 with no tilt. Both parts use one
     function: walk from each tree p1 along an edge v = (dx, dy) to p2,
     then check the two corners you get by turning v 90 degrees.
  3. Prune candidates before looking at them. Corner p1 + (dy, -dx) has
     to stay on the map, so dx <= col1 and row1 + dx + dy < height. Each
     row's column list is sorted, so bisect jumps straight to the valid
     window.
"""

import time
from bisect import bisect_right

STRIDE = 1 << 10  # > 2 * grid width, so a negative column can't alias a real tree


def parse(text):
    lines = text.splitlines()
    cols_by_row = [[c for c, ch in enumerate(line) if ch == "#"] for line in lines]
    trees = {r * STRIDE + c for r, cols in enumerate(cols_by_row) for c in cols}
    return cols_by_row, trees


def count_squares(cols_by_row, trees, rotated):
    """Count each square exactly once, from its top-left-most edge.

    Every square has exactly one edge vector (dx, dy) with dx >= 0 and dy > 0
    (rows go down, columns go right). Rotating that vector 90 degrees gives
    (dy, -dx). So the other two corners are p1 + (dy, -dx) and p2 + (dy, -dx).
    For part 1, dx must be 0: a flat top edge with corners straight below it.
    """
    height = len(cols_by_row)
    total = 0
    for r1, row1 in enumerate(cols_by_row):
        room_below = height - 1 - r1  # dx + dy must not exceed this
        for c1 in row1:
            p1 = r1 * STRIDE + c1
            max_dx = min(c1, room_below - 1) if rotated else 0
            for dx in range(max_dx + 1):
                row2 = cols_by_row[r1 + dx]
                # p2's column is c2 = c1 + dy, with 1 <= dy <= room_below - dx
                lo = bisect_right(row2, c1)
                hi = bisect_right(row2, c1 + room_below - dx)
                for c2 in row2[lo:hi]:
                    dy = c2 - c1
                    p3 = p1 + dy * STRIDE - dx  # p1 + (dy, -dx)
                    p4 = p3 + dx * STRIDE + dy  # p2 + (dy, -dx) == p3 + (dx, dy)
                    if p3 in trees and p4 in trees:
                        total += 1
    return total


def timed(name, fn):
    start = time.perf_counter()
    answer = fn()
    elapsed_ms = (time.perf_counter() - start) * 1000
    print(f"{name}: {answer}  ({elapsed_ms:.2f} ms)")


if __name__ == "__main__":
    with open("input.txt") as f:
        cols_by_row, trees = parse(f.read())
    timed("Part 1", lambda: count_squares(cols_by_row, trees, rotated=False))
    timed("Part 2", lambda: count_squares(cols_by_row, trees, rotated=True))
