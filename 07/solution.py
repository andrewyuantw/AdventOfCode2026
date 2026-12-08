from collections import defaultdict, deque
from z3 import Real, Solver, sat

with open('input.txt') as file:
    lines = file.read().splitlines()

def tokenize_is_line(line):
    id, coordinate = line.split(" is at ")
    x, y = coordinate.split(",")
    return (id, int(x), int(y))

def tokenize_from_line(line):
    id, rest_of_line = line.split(" is ")
    coordinate, reference_id = rest_of_line.split(" from ")
    dx, dy = coordinate.split(",")
    return (id, reference_id, int(dx), int(dy))

def tokenize_between_line(line):
    id, rest_of_line = line.split(" is between ")
    ref1, ref2 = rest_of_line.split(" and ")
    return (id, ref1, ref2)

# dependency_graph[key] = [values] -> this means to find the coordinate of 'key',
# we need to have found all coordinates of values
dependency_graph = defaultdict(list)
delta_map = {}
known_coordinates = {}

# Part 2: every line also becomes a z3 constraint on that location's (x, y)
solver = Solver()
z3_coordinates = {}

def z3_coordinate(id):
    if id not in z3_coordinates:
        z3_coordinates[id] = (Real(id + "_x"), Real(id + "_y"))
    return z3_coordinates[id]

for line in lines:
    if "from" in line:
        id, reference_id, dx, dy = tokenize_from_line(line)
        dependency_graph[id].append(reference_id)
        delta_map[id] = (dx, dy)

        (x, y), (ref_x, ref_y) = z3_coordinate(id), z3_coordinate(reference_id)
        solver.add(x == ref_x + dx, y == ref_y + dy)
    elif "between" in line:
        id, ref1, ref2 = tokenize_between_line(line)
        dependency_graph[id] += [ref1, ref2]

        (x, y), (x1, y1), (x2, y2) = z3_coordinate(id), z3_coordinate(ref1), z3_coordinate(ref2)
        # "halfway between" written as 2 * mid = a + b to avoid division
        solver.add(2 * x == x1 + x2, 2 * y == y1 + y2)
    else:
        id, x, y = tokenize_is_line(line)
        known_coordinates[id] = (x, y)

        z3_x, z3_y = z3_coordinate(id)
        solver.add(z3_x == x, z3_y == y)

def evaluate_coordinate(id, known_coordinates):
    if id in known_coordinates:
        return known_coordinates[id]
    else:
        dependencies = dependency_graph[id]
        if len(dependencies) == 1:
            old_x, old_y = evaluate_coordinate(dependencies[0], known_coordinates)
            dx, dy = delta_map[id]
            return (old_x + dx, old_y + dy)
        elif len(dependencies) == 2:
            x1, y1 = evaluate_coordinate(dependencies[0], known_coordinates)
            x2, y2 = evaluate_coordinate(dependencies[1], known_coordinates)
            return ((x1 + x2) / 2, (y1 + y2) / 2)

# Unlike evaluate_coordinate, z3 solves all the constraints at once, so it also
# handles locations that only get pinned down by several lines together (like X)
def solve_coordinate(id):
    assert solver.check() == sat
    model = solver.model()
    x, y = z3_coordinates[id]
    return (model.eval(x), model.eval(y))

# Part 1
print(evaluate_coordinate("SHOVEL", known_coordinates))

# Part 2
print(solve_coordinate("X"))