use std::collections::{HashMap, HashSet, VecDeque};
use std::fs;
use std::time::Instant;

// `defaultdict(list)` of light IDs. The keys and values are `&str` slices that
// borrow from the input text instead of copying each ID into a new String.
// The `'a` ("lifetime") says the map can't outlive the text it borrows from.
type AdjacencyTable<'a> = HashMap<&'a str, Vec<&'a str>>;

// Returns the table plus the order its keys were first seen in. Python dicts
// remember insertion order; Rust's HashMap does not (its order can change
// from run to run). Part 2's hand-derived orientation only holds for the
// corners Python finds first, so the port needs Python's order.
fn parse(input: &str) -> (AdjacencyTable<'_>, Vec<&str>) {
    let mut adjacency_table: AdjacencyTable = HashMap::new();
    let mut insertion_order = Vec::new();
    for instruction in input.lines() {
        // `a, b = s.split('-')`. `split_once` returns None if there's no '-'.
        let (source_node, destination_nodes) = instruction.split_once('-').unwrap();
        for destination_node in destination_nodes.split(',') {
            for (key, value) in [(source_node, destination_node), (destination_node, source_node)] {
                if !adjacency_table.contains_key(key) {
                    insertion_order.push(key);
                }
                adjacency_table.entry(key).or_default().push(value);
            }
        }
    }
    (adjacency_table, insertion_order)
}

fn find_connected_nodes_given_traversal_length<'a>(
    adjacency_table: &AdjacencyTable<'a>,
    traversal_length: i64,
    starting_node: &'a str,
) -> HashSet<&'a str> {
    let mut bfs = VecDeque::from([(starting_node, 0)]);
    let mut visited = HashSet::from([starting_node]);
    let mut connected_nodes = HashSet::new();

    while let Some((curr_node, traversals)) = bfs.pop_front() {
        if traversals == traversal_length {
            connected_nodes.insert(curr_node);
        } else {
            for &neighbor in &adjacency_table[curr_node] {
                // `.insert()` returns true only if it was new: `if not in` + `add`.
                if visited.insert(neighbor) {
                    bfs.push_back((neighbor, traversals + 1));
                }
            }
        }
    }
    connected_nodes
}

fn find_num_edges_between_nodes(adjacency_table: &AdjacencyTable, starting_node: &str, ending_node: &str) -> i64 {
    if starting_node == ending_node {
        return 0;
    }
    let mut bfs = VecDeque::from([(starting_node, 0)]);
    let mut visited = HashSet::from([starting_node]);
    while let Some((curr_node, traversals)) = bfs.pop_front() {
        for &neighbor in &adjacency_table[curr_node] {
            if neighbor == ending_node {
                return traversals + 1;
            }
            if visited.insert(neighbor) {
                bfs.push_back((neighbor, traversals + 1));
            }
        }
    }
    // Python falls off the end and returns None here. Rust makes you say what
    // happens; the grid is connected, so this can't be reached.
    unreachable!("{ending_node} is not connected to {starting_node}")
}

// The Python reads these from module-level globals. Rust has no mutable
// globals like that, so they are bundled in a struct and passed around.
struct Grid<'a> {
    adjacency_table: AdjacencyTable<'a>,
    square_length: i64,
    corners_of_grid: Vec<&'a str>,
}

impl<'a> Grid<'a> {
    fn new(input: &'a str) -> Self {
        let (adjacency_table, insertion_order) = parse(input);
        // `max_num ** 0.5`. Python keeps 41.0 as a float; here it's cast to an
        // integer right away, which also avoids the `19.0`-style output.
        let square_length = (adjacency_table.len() as f64).sqrt() as i64;
        // `[key for key in d if len(d[key]) == 2]` as an iterator chain,
        // walking the keys in insertion order like Python does.
        let corners_of_grid = insertion_order
            .into_iter()
            .filter(|key| adjacency_table[key].len() == 2)
            .collect();
        Grid { adjacency_table, square_length, corners_of_grid }
    }

    fn find_reference_corners(&self) -> (&'a str, &'a str) {
        for &corner in &self.corners_of_grid {
            for &corner2 in &self.corners_of_grid {
                if corner != corner2
                    && find_num_edges_between_nodes(&self.adjacency_table, corner, corner2)
                        == self.square_length - 1
                {
                    return (corner, corner2);
                }
            }
        }
        unreachable!("no two corners share an edge")
    }

    // Same formula as the Python, including its naming: the value called `y`
    // is really the distance from the A-B edge (see the review), so the pair
    // comes back as (y, x). The pen-and-paper step below works with that.
    fn get_coordinate_off_of_reference_corners(&self, reference_a: &str, reference_b: &str, node_id: &str) -> (i64, i64) {
        let dist1 = find_num_edges_between_nodes(&self.adjacency_table, node_id, reference_a);
        let dist2 = find_num_edges_between_nodes(&self.adjacency_table, node_id, reference_b);
        // Python's `/ 2` gives a float; the sum is always even, so `/` on
        // integers (which rounds down, like //) is exact here.
        let y = (dist1 + dist2 - self.square_length + 1) / 2;
        (dist1 - y, y)
    }
}

fn part1(grid: &Grid) -> String {
    // `int((square_length // 2) * 2)`
    let traversal_length = (grid.square_length / 2) * 2;
    // `common = None` becomes `Option<HashSet>`: None until the first corner.
    let mut common: Option<HashSet<&str>> = None;
    for &corner in &grid.corners_of_grid {
        let reachable = find_connected_nodes_given_traversal_length(&grid.adjacency_table, traversal_length, corner);
        common = Some(match common {
            None => reachable,
            // `common & reachable`: `&` on two &HashSets builds the intersection.
            Some(common) => &common & &reachable,
        });
    }
    // Python prints the set, {'538'}. Here we take its single element.
    common.unwrap().into_iter().next().unwrap().to_string()
}

fn part2(grid: &Grid) -> String {
    let (corner_a, corner_b) = grid.find_reference_corners();
    let (x1, y1) = grid.get_coordinate_off_of_reference_corners(corner_a, corner_b, "1");
    let (x2026, y2026) = grid.get_coordinate_off_of_reference_corners(corner_a, corner_b, "2026");

    // The pen-and-paper step, written out. For this input, both axes come out
    // flipped compared to the real coordinates, so the offset from light 1 is
    // subtracted rather than added. (Hand-derived: specific to this input.)
    let (real_x1, real_y1) = (47, 30);
    let (dx, dy) = (x2026 - x1, y2026 - y1);
    format!("{},{}", real_x1 - dx, real_y1 - dy)
}

type Part = fn(&Grid) -> String;

fn main() {
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");
    let grid = Grid::new(&input);

    let parts: [(&str, Part); 2] = [("Part 1", part1), ("Part 2", part2)];
    for (name, part) in parts {
        let start = Instant::now();
        let answer = part(&grid);
        println!("{name}: {answer}  ({:.2?})", start.elapsed());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let grid = Grid::new("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3");
        assert_eq!(part1(&grid), "6");
    }
}
