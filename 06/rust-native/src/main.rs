use std::collections::VecDeque;
use std::fs;
use std::time::Instant;

/// The lights where (ID, x, y) lands once the grid is oriented, and the target.
const REFERENCES: [(usize, i32, i32); 3] = [(1, 47, 30), (2, 29, 59), (3, 56, 35)];
const TARGET: usize = 2026;

/// The wiring, indexed by light ID. IDs are small numbers (at most 2026 here),
/// so a `Vec` indexed by ID replaces a `HashMap<&str, _>`: no hashing, no
/// strings. IDs that aren't in the input just have an empty neighbor list.
struct Grid {
    neighbors: Vec<Vec<usize>>,
    side: i32, // lights per edge, minus 1
}

impl Grid {
    fn parse(input: &str) -> Self {
        let mut neighbors: Vec<Vec<usize>> = Vec::new();
        let mut connect = |a: usize, b: usize| {
            let needed = a.max(b) + 1;
            if neighbors.len() < needed {
                neighbors.resize(needed, Vec::new());
            }
            neighbors[a].push(b);
            neighbors[b].push(a);
        };
        for line in input.lines() {
            let (node, rest) = line.split_once('-').expect("ID-ID,ID,...");
            let node = node.parse().unwrap();
            for other in rest.split(',') {
                connect(node, other.parse().unwrap());
            }
        }
        let lights = neighbors.iter().filter(|n| !n.is_empty()).count();
        // `isqrt` is an exact integer square root (Python's math.isqrt).
        let side = lights.isqrt() as i32 - 1;
        Grid { neighbors, side }
    }

    /// BFS from `start`: the number of wires to every light (u32::MAX = absent).
    fn distances_from(&self, start: usize) -> Vec<u32> {
        let mut dist = vec![u32::MAX; self.neighbors.len()];
        dist[start] = 0;
        let mut queue = VecDeque::from([start]);
        while let Some(node) = queue.pop_front() {
            for &next in &self.neighbors[node] {
                if dist[next] == u32::MAX {
                    dist[next] = dist[node] + 1;
                    queue.push_back(next);
                }
            }
        }
        dist
    }

    /// (row, col) for every light, with corner A at (0, 0) and corner B at (0, side).
    ///
    /// For any light: dist_a = row + col and dist_b = row + (side - col).
    /// Subtracting gives col; then row = dist_a - col. Two BFS runs place
    /// every light in the grid.
    fn coordinates(&self) -> Vec<(i32, i32)> {
        let corners: Vec<usize> = (0..self.neighbors.len())
            .filter(|&id| self.neighbors[id].len() == 2)
            .collect();
        let from_a = self.distances_from(corners[0]);
        let corner_b = *corners
            .iter()
            .find(|&&c| from_a[c] as i32 == self.side)
            .expect("a corner on the same edge as A");
        let from_b = self.distances_from(corner_b);

        from_a
            .iter()
            .zip(&from_b)
            .map(|(&a, &b)| {
                if a == u32::MAX {
                    return (i32::MIN, i32::MIN); // an ID that isn't in the grid
                }
                let col = (a as i32 - b as i32 + self.side) / 2;
                (a as i32 - col, col)
            })
            .collect()
    }
}

/// A rotation or flip of the plane, as a 2x2 matrix [[a, b], [c, d]] of 0s and ±1s.
type Orientation = [[i32; 2]; 2];

/// All 8 symmetries of a square: 4 rotations, each with or without a flip.
const ORIENTATIONS: [Orientation; 8] = [
    [[1, 0], [0, 1]],
    [[0, -1], [1, 0]],
    [[-1, 0], [0, -1]],
    [[0, 1], [-1, 0]],
    [[1, 0], [0, -1]],
    [[-1, 0], [0, 1]],
    [[0, 1], [1, 0]],
    [[0, -1], [-1, 0]],
];

fn apply([[a, b], [c, d]]: Orientation, (r, col): (i32, i32)) -> (i32, i32) {
    (a * r + b * col, c * r + d * col)
}

fn part1(grid: &Grid, coords: &[(i32, i32)]) -> usize {
    let middle = (grid.side / 2, grid.side / 2);
    coords.iter().position(|&rc| rc == middle).expect("a middle light")
}

/// Try each orientation: shift it so the first reference lands on its spot,
/// then keep it only if the others land on theirs too. Three references pin
/// down the answer; two would leave a mirror image as a second candidate.
fn locate(coords: &[(i32, i32)], references: &[(usize, i32, i32)], target: usize) -> Option<(i32, i32)> {
    let (id1, x1, y1) = references[0];
    ORIENTATIONS.into_iter().find_map(|m| {
        let (rx, ry) = apply(m, coords[id1]);
        let place = |id: usize| {
            let (x, y) = apply(m, coords[id]);
            (x + x1 - rx, y + y1 - ry)
        };
        // `bool.then(f)` is `Some(f())` if true, else `None`; find_map stops at
        // the first Some.
        references
            .iter()
            .all(|&(id, x, y)| place(id) == (x, y))
            .then(|| place(target))
    })
}

fn part2(coords: &[(i32, i32)]) -> String {
    let (x, y) = locate(coords, &REFERENCES, TARGET).expect("an orientation that fits");
    format!("{x},{y}")
}

fn timed<T: std::fmt::Display>(name: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = f();
    println!("{name}: {answer}  ({:.2?})", start.elapsed());
}

fn main() {
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");
    let grid = Grid::parse(&input);
    let coords = grid.coordinates();

    timed("Part 1", || part1(&grid, &coords));
    timed("Part 2", || part2(&coords));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn part1_example() {
        let grid = Grid::parse(EXAMPLE);
        assert_eq!(part1(&grid, &grid.coordinates()), 6);
    }

    #[test]
    fn example_orientation() {
        // The puzzle's example: 1 at (11,20), 2 at (10,22), 3 at (12,20) puts 7 at (12,22).
        let coords = Grid::parse(EXAMPLE).coordinates();
        let refs = [(1, 11, 20), (2, 10, 22), (3, 12, 20)];
        assert_eq!(locate(&coords, &refs, 7), Some((12, 22)));
    }
}
