import time
from collections import defaultdict

def hash_coordinate(a, b):
    return a * 10000000 + b

with open('input.txt') as file:
    tree_locations = set()
    tree_location_by_line = defaultdict(list)
    line_counter = 0
    for line_number, line in enumerate(file.read().splitlines()):
        for char_number, c in enumerate(line):
            if c == "#":
                tree_locations.add(hash_coordinate(line_number, char_number))
                tree_location_by_line[line_number].append(char_number)
    for row in tree_location_by_line.values():
        row.sort()

    def find_potential_corners_to_right(x, y):
        ret = []
        for y_candidate in tree_location_by_line[x]:
            if y_candidate > y:
                ret.append((x, y_candidate))
        return ret

    def part1():
        total_squares = 0
        for x1 in tree_location_by_line.keys():
            for y1 in tree_location_by_line[x1]:
                possible_candidates = find_potential_corners_to_right(x1, y1)
                for x2, y2 in possible_candidates:
                    delta = y2 - y1
                    candidate_corner_1 = hash_coordinate(x1 + delta, y1)
                    candidate_corner_2 = hash_coordinate(x2 + delta, y2)
                    if candidate_corner_1 in tree_locations and candidate_corner_2 in tree_locations:
                        total_squares += 1
        return total_squares

    def find_potential_corners_to_right_and_bottom(x, y):
            ret = []
            for x_candidate in tree_location_by_line.keys():
                if x_candidate >= x:
                    for y_candidate in tree_location_by_line[x_candidate]:
                        if y_candidate > y:
                            ret.append((x_candidate, y_candidate))
            return ret
    
    def part2():
        total_squares = 0
        for x1 in tree_location_by_line.keys():
            for y1 in tree_location_by_line[x1]:
                possible_candidates = find_potential_corners_to_right_and_bottom(x1, y1)
                for x2, y2 in possible_candidates:
                    dx, dy = abs(x1 - x2), abs(y1 - y2)
                    candidate_corner_1 = hash_coordinate(x1 + dy, y1 - dx)
                    candidate_corner_2 = hash_coordinate(x2 + dy, y2 - dx)
                    if candidate_corner_1 in tree_locations and candidate_corner_2 in tree_locations:
                        total_squares += 1
        return total_squares

    for name, part in (("Part 1", part1), ("Part 2", part2)):
        start = time.perf_counter()
        answer = part()
        elapsed_ms = (time.perf_counter() - start) * 1000
        print(f"{name}: {answer}  ({elapsed_ms:.2f} ms)")

        
    