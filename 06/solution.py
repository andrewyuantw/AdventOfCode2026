from collections import defaultdict, deque

with open('input.txt') as file:
    instructions = file.read().splitlines()

adjacency_table = defaultdict(list)

for instruction in instructions:
    source_node, destination_nodes = instruction.split('-')
    for destination_node in destination_nodes.split(","):
        adjacency_table[source_node].append(destination_node)
        adjacency_table[destination_node].append(source_node)

max_num = len(adjacency_table.keys())
square_length = max_num ** 0.5
traversal_length = int((square_length // 2) * 2)

def find_connected_nodes_given_traversal_length(traversal_length, starting_node):
    bfs = deque([(starting_node, 0)])
    visited = {starting_node}
    connected_nodes = set()

    while bfs:
        curr_node, traversals = bfs.popleft()
        if traversals == traversal_length:
            connected_nodes.add(curr_node)
        else:
            for neighbor in adjacency_table[curr_node]:
                if neighbor not in visited:
                    visited.add(neighbor)
                    bfs.append((neighbor, traversals + 1))
    return connected_nodes

corners_of_grid = [key for key in adjacency_table.keys() if len(adjacency_table[key]) == 2]

common = None
for corner in corners_of_grid:
    reachable = find_connected_nodes_given_traversal_length(traversal_length, corner)
    common = reachable if common is None else common & reachable

### Part 1
print(common)

# For Part 2, I didn't have a generic solution, but rather used Python to 
# assist with solving my one-time input

def find_num_edges_between_nodes(starting_node, ending_node):
    if starting_node == ending_node:
        return 0
    bfs = deque([(starting_node, 0)])
    visited = {starting_node}
    while bfs:
        curr_node, traversals = bfs.popleft()
        for neighbor in adjacency_table[curr_node]:
            if neighbor == ending_node:
                return traversals + 1
            if neighbor not in visited:
                visited.add(neighbor)
                bfs.append((neighbor, traversals + 1))

def find_reference_corners():
    for corner in corners_of_grid:
        for corner2 in corners_of_grid:
            if corner != corner2:
                if find_num_edges_between_nodes(corner, corner2) == square_length - 1:
                    return(corner, corner2)

def get_coordinate_off_of_reference_corners(reference_a, reference_b, node_id):
    dist1 = find_num_edges_between_nodes(node_id, reference_a)
    dist2 = find_num_edges_between_nodes(node_id, reference_b)
    y = (dist1 + dist2 - square_length + 1) / 2
    return (dist1 - y, y)

# Assume corner A and corner B are (0,0) and (0, square_length)
# handle rotation later
cornerA, cornerB = find_reference_corners()
print((cornerA, cornerB)) 

x1, y1 = get_coordinate_off_of_reference_corners(cornerA, cornerB, "1")
x2, y2 = get_coordinate_off_of_reference_corners(cornerA, cornerB, "2")
x3, y3 = get_coordinate_off_of_reference_corners(cornerA, cornerB, "3")

print(get_coordinate_off_of_reference_corners(cornerA, cornerB, "2026"))
print((x1, y1))
print((x2, y2))
print((x3, y3))

# From here, I used pen and paper.
# Using the relative positions between point 1 and 2, I could tell for my input, 
# the x, y positions were flipped:
#     +x on my reference coordinate was -x in the actual coordinate
#     +y on my reference coordinate was -y in the actual coordinate
# Since I got coordinates off of my reference corners, I knew "2016" was 
# +6 on the reference x axis, and -22 on the reference y axis relative of "1"'s point
# This meant -6 on x axis and +22 on y axis off of 1's coordinate given to me on the site.