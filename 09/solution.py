from collections import deque
from enum import Enum

class EdgeStatus(Enum):
    OPEN = 0
    CLOSED = 1
    UNKNOWN = 2

class Edge(Enum):
    TOP = 0
    BOTTOM = 1
    RIGHT = 2
    LEFT = 3

trace_print_times = {
    "|": 2,
    "-": 3,
    "F": 5,
    "7": 7,
    "L": 11,
    "J": 13
}

with open('input.txt') as file:
    grid = [list(line) for line in file.read().splitlines()]

def debug_grid():
    for row in grid:
        print("".join(row))

def is_in_bounds(row_index, col_index, grid):
    return 0 <= row_index < len(grid) and 0 <= col_index < len(grid[0])

def get_top_neighbor_status(row_index, col_index, connected_components, bypass_check):
    if row_index == 0:
        return EdgeStatus.CLOSED
    neighbor = grid[row_index - 1][col_index]
    if neighbor in ["F", "7", "|"]:
        return EdgeStatus.OPEN
    if neighbor in ["-", "J", "L", "#"]:
        return EdgeStatus.CLOSED
    if not bypass_check:
        for component in connected_components:
            if (row_index, col_index) in component and (row_index - 1, col_index) in component:
                return EdgeStatus.CLOSED
    return EdgeStatus.UNKNOWN

def get_bottom_neighbor_status(row_index, col_index, connected_components, bypass_check):
    if row_index + 1 >= len(grid):
        return EdgeStatus.CLOSED
    neighbor = grid[row_index + 1][col_index]
    if neighbor in ["J", "L", "|"]:
        return EdgeStatus.OPEN
    if neighbor in ["-", "F", "7", "#"]:
        return EdgeStatus.CLOSED
    if not bypass_check:
        for component in connected_components:
            if (row_index, col_index) in component and (row_index + 1, col_index) in component:
                return EdgeStatus.CLOSED
    return EdgeStatus.UNKNOWN

def get_right_neighbor_status(row_index, col_index, connected_components, bypass_check):
    if col_index + 1 >= len(grid[0]):
        return EdgeStatus.CLOSED
    neighbor = grid[row_index][col_index + 1]
    if neighbor in ["J", "7", "-"]:
        return EdgeStatus.OPEN
    if neighbor in ["|", "F", "L", "#"]:
        return EdgeStatus.CLOSED
    if not bypass_check:
        for component in connected_components:
            if (row_index, col_index) in component and (row_index, col_index + 1) in component:
                return EdgeStatus.CLOSED
    return EdgeStatus.UNKNOWN

def get_left_neighbor_status(row_index, col_index, connected_components, bypass_check):
    if col_index == 0:
        return EdgeStatus.CLOSED
    neighbor = grid[row_index][col_index - 1]
    if neighbor in ["F", "L", "-"]:
        return EdgeStatus.OPEN
    if neighbor in ["|", "J", "7", "#"]:
        return EdgeStatus.CLOSED
    if not bypass_check:
        for component in connected_components:
            if (row_index, col_index) in component and (row_index, col_index - 1) in component:
                return EdgeStatus.CLOSED
    return EdgeStatus.UNKNOWN

def derive_value_open(edge_status):
    if edge_status[Edge.TOP] == EdgeStatus.OPEN:
        if edge_status[Edge.BOTTOM] == EdgeStatus.OPEN:
            return "|"
        elif edge_status[Edge.LEFT] == EdgeStatus.OPEN:
            return "J"
        elif edge_status[Edge.RIGHT] == EdgeStatus.OPEN:
            return "L"
    elif edge_status[Edge.BOTTOM] == EdgeStatus.OPEN:
        if edge_status[Edge.LEFT] == EdgeStatus.OPEN:
            return "7"
        elif edge_status[Edge.RIGHT] == EdgeStatus.OPEN:
            return "F"
    elif edge_status[Edge.LEFT] == EdgeStatus.OPEN:
        return "-"

def derive_value_closed(edge_status):
    if edge_status[Edge.TOP] == EdgeStatus.CLOSED:
        if edge_status[Edge.BOTTOM] == EdgeStatus.CLOSED:
            return "-"
        elif edge_status[Edge.LEFT] == EdgeStatus.CLOSED:
            return "F"
        elif edge_status[Edge.RIGHT] == EdgeStatus.CLOSED:
            return "7"
    elif edge_status[Edge.BOTTOM] == EdgeStatus.CLOSED:
        if edge_status[Edge.LEFT] == EdgeStatus.CLOSED:
            return "L"
        elif edge_status[Edge.RIGHT] == EdgeStatus.CLOSED:
            return "J"
    elif edge_status[Edge.LEFT] == EdgeStatus.CLOSED:
        return "|"

def get_grid_print_time(grid):
    return sum(
            trace_print_times[value] * (1 + row_index + 1000 * col_index)
            for row_index, row in enumerate(grid)
            for col_index, value in enumerate(row)
            if value in trace_print_times
        )

def bfs_traversal_from_index(row_index, col_index, grid):
    bfs = deque([(row_index, col_index)])
    visited = {(row_index, col_index)}
    while bfs:
        row_index, col_index = bfs.popleft()
        value = grid[row_index][col_index]
        candidate_neighbors = []
        match value:
            case "|":
                candidate_neighbors = [(row_index + 1, col_index), (row_index - 1, col_index)]
            case "-":
                candidate_neighbors = [(row_index, col_index + 1), (row_index, col_index - 1)]
            case "F":
                candidate_neighbors = [(row_index + 1, col_index), (row_index, col_index + 1)]
            case "L":
                candidate_neighbors = [(row_index - 1, col_index), (row_index, col_index + 1)]
            case "J":
                candidate_neighbors = [(row_index - 1, col_index), (row_index, col_index - 1)]
            case "7":
                candidate_neighbors = [(row_index + 1, col_index), (row_index, col_index - 1)]
        for x, y in candidate_neighbors:
            if is_in_bounds(x, y, grid) and (x, y) not in visited:
                visited.add((x, y))
                bfs.append((x, y))
    return visited

def get_connected_components_from_grid(grid):
    connected_components = list()
    visited = set()
    for row_index, row in enumerate(grid):
        for col_index, value in enumerate(row):
            if value in ".#" or (row_index, col_index) in visited:
                continue
            component = bfs_traversal_from_index(row_index, col_index, grid)
            visited |= component
            connected_components.append(component)
    return connected_components

def find_connected_component_given_element(element, connected_components):
    for component in connected_components:
        if element in component:
            return component
    return set()

def add_new_value_to_connected_components(row_index, col_index, grid, connected_components):
    value = grid[row_index][col_index]
    match value:
        case '|':
            connected_squares = [(row_index - 1, col_index), (row_index + 1, col_index)]
        case '-':
            connected_squares = [(row_index, col_index - 1), (row_index, col_index + 1)]
        case 'F':
            connected_squares = [(row_index + 1, col_index), (row_index, col_index + 1)]
        case '7':
            connected_squares = [(row_index + 1, col_index ), (row_index, col_index - 1)]
        case 'L':
            connected_squares = [(row_index - 1, col_index), (row_index, col_index + 1)]
        case 'J':
            connected_squares = [(row_index - 1, col_index), (row_index, col_index - 1)]
    first_component = find_connected_component_given_element(connected_squares[0], connected_components)
    second_component = find_connected_component_given_element(connected_squares[1], connected_components)
 
    combined_component = first_component.union(second_component).union({(row_index, col_index)}).union(set(connected_squares))
    for component in (first_component, second_component):
        if component in connected_components:
            connected_components.remove(component)
    connected_components.append(combined_component)

def get_remaining_unknowns(grid):
    return sum(row.count(".") for row in grid)

def deduce_all_possibilities_grid(grid, is_part_1):
    connected_components = get_connected_components_from_grid(grid)

    new_info_gained_last_round = -1
    while new_info_gained_last_round != 0:
        new_info_gained_last_round = 0
        allow_cycle = is_part_1 or get_remaining_unknowns(grid) == 2

        for row_index, row in enumerate(grid):
            for col_index, value in enumerate(row):
                if value != ".":
                    continue
                
                edge_status = {
                    Edge.TOP: get_top_neighbor_status(row_index, col_index, connected_components, allow_cycle),
                    Edge.BOTTOM: get_bottom_neighbor_status(row_index, col_index, connected_components, allow_cycle),
                    Edge.RIGHT: get_right_neighbor_status(row_index, col_index, connected_components, allow_cycle),
                    Edge.LEFT: get_left_neighbor_status(row_index, col_index, connected_components, allow_cycle),
                }

                statuses = list(edge_status.values())

                # I need either two closes or two opens to make a call
                if statuses.count(EdgeStatus.OPEN) == 2:
                    grid[row_index][col_index] = derive_value_open(edge_status)
                    add_new_value_to_connected_components(row_index, col_index, grid, connected_components)
                    new_info_gained_last_round += 1
                elif statuses.count(EdgeStatus.CLOSED) == 2:
                    grid[row_index][col_index] = derive_value_closed(edge_status)
                    add_new_value_to_connected_components(row_index, col_index, grid, connected_components)
                    new_info_gained_last_round += 1

# Part 1
deduce_all_possibilities_grid(grid, True)
print(get_grid_print_time(grid))
# Part 2
deduce_all_possibilities_grid(grid, False)
print(get_grid_print_time(grid))