use std::fs;
use std::time::Instant;

/// The map, stored two ways:
/// - `is_tree`: a flat grid of bools, so "is there a tree at (r, c)?" is one
///   array index (no hashing at all).
/// - `cols_by_row`: each row's tree columns in ascending order, for fast scanning.
struct Forest {
    width: usize,
    is_tree: Vec<bool>,
    cols_by_row: Vec<Vec<usize>>,
}

impl Forest {
    fn parse(input: &str) -> Self {
        let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
        let width = rows.first().map_or(0, |r| r.len());
        let is_tree = rows.iter().flat_map(|r| r.iter().map(|&b| b == b'#')).collect();
        let cols_by_row = rows
            .iter()
            .map(|r| (0..r.len()).filter(|&c| r[c] == b'#').collect())
            .collect();
        Forest { width, is_tree, cols_by_row }
    }

    fn height(&self) -> usize {
        self.cols_by_row.len()
    }

    fn tree(&self, r: usize, c: usize) -> bool {
        self.is_tree[r * self.width + c]
    }

    /// Counts every square exactly once, starting from its "top" edge.
    ///
    /// Every square has exactly one edge vector (dx, dy) with dx >= 0 and
    /// dy > 0 (rows go down, columns go right). Turning it 90 degrees gives
    /// (dy, -dx), so the other two corners are p1 + (dy, -dx) and p2 + (dy, -dx).
    /// Part 1 (grid-aligned) is the same search restricted to dx == 0.
    ///
    /// Both new corners must be on the map, which bounds the search ahead of time:
    ///   - column c1 - dx >= 0              =>  dx <= c1
    ///   - row r1 + dx + dy <= height - 1   =>  dy <= room - dx
    ///
    /// Inside those bounds every index is valid, so no per-lookup checks are needed.
    fn count_squares(&self, rotated: bool) -> usize {
        let mut total = 0;
        for (r1, row1) in self.cols_by_row.iter().enumerate() {
            let room = self.height() - 1 - r1;
            for &c1 in row1 {
                let max_dx = if rotated { c1.min(room.saturating_sub(1)) } else { 0 };
                for dx in 0..=max_dx {
                    let row2 = &self.cols_by_row[r1 + dx];
                    // Columns c2 in (c1, c1 + room - dx]. `partition_point` is
                    // Rust's bisect: the index where the predicate stops being true.
                    let lo = row2.partition_point(|&c| c <= c1);
                    let hi = row2.partition_point(|&c| c <= c1 + room - dx);
                    total += row2[lo..hi]
                        .iter()
                        .filter(|&&c2| {
                            let dy = c2 - c1;
                            self.tree(r1 + dy, c1 - dx) && self.tree(r1 + dx + dy, c2 - dx)
                        })
                        .count();
                }
            }
        }
        total
    }
}

fn timed<T: std::fmt::Display>(name: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = f();
    println!("{name}: {answer}  ({:.2?})", start.elapsed());
}

fn main() {
    let input = fs::read_to_string("../input.txt").expect("could not read ../input.txt");
    let forest = Forest::parse(&input);

    timed("Part 1", || forest.count_squares(false));
    timed("Part 2", || forest.count_squares(true));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn both(map: &str) -> (usize, usize) {
        let f = Forest::parse(map);
        (f.count_squares(false), f.count_squares(true))
    }

    #[test]
    fn examples() {
        assert_eq!(both("#...#\n.....\n.....\n.....\n#...#"), (1, 1));
        assert_eq!(both(".#...\n....#\n.....\n#....\n...#."), (0, 1));
        assert_eq!(both("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), (1, 5));
        assert_eq!(both("#.#.#\n.....\n#.#.#\n.....\n#.#.#").0, 5);
        assert_eq!(both(&["#####"; 5].join("\n")).0, 30);
        assert_eq!(both(&["#######"; 7].join("\n")).1, 196);
        assert_eq!(both("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#").1, 6);
        assert_eq!(both("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..").1, 6);
    }
}
