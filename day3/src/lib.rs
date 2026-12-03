use shared::RefIteratorExtensions;

pub fn aoc_algo(is_part_2: bool, program: &str) -> i64 {
    let is_part_1 = !is_part_2;

    let forest = Forest::new(
        program
            .lines()
            .map(str::trim)
            .reject_ref(str::is_empty)
            .map(str::chars)
            .map(|row| {
                row.map(|c| match c {
                    '#' => Position::Tree,
                    '.' => Position::Ground,
                    _ => panic!("invalid input"),
                })
            })
            .map(Iterator::collect::<Vec<_>>)
            .collect::<Vec<Vec<Position>>>(),
    );

    let mut squares = 0;

    for row in 0..forest.rows {
        for col in 0..forest.cols {
            if let Some(top_left) = forest.at(row, col)
                && top_left.is_tree()
            {
                let max_rotation = if is_part_1 { 1 } else { col + 1 };
                squares += match_squares(row, col, &forest, max_rotation);
            }
        }
    }

    squares
}

fn match_squares(row: usize, col: usize, forest: &Forest, max_rotation: usize) -> i64 {
    let mut squares = 0;

    for rotation in 0..max_rotation {
        let mut i = 1;
        while row + i < forest.rows && col + i < forest.cols {
            if let Some(top_right) = forest.at(row + rotation, col + i)
                && let Some(bottom_left) = forest.at(row + i, col - rotation)
                && let Some(bottom_right) = forest.at(row + i + rotation, col + i - rotation)
            {
                if top_right.is_tree() && bottom_left.is_tree() && bottom_right.is_tree() {
                    squares += 1;
                }
            }
            i += 1;
        }
    }
    squares
}

#[derive(Debug, Clone, Copy)]
enum Position {
    Tree,
    Ground,
}

impl Position {
    fn is_tree(&self) -> bool {
        matches!(self, Position::Tree)
    }
}

struct Forest {
    trees: Vec<Vec<Position>>,
    rows: usize,
    cols: usize,
}

impl Forest {
    fn new(trees: Vec<Vec<Position>>) -> Self {
        let rows = trees.len();
        let cols = trees[0].len();
        Self { trees, rows, cols }
    }

    fn at(&self, row: usize, col: usize) -> Option<&Position> {
        self.trees.get(row).and_then(|r| r.get(col))
    }
}

#[cfg(test)]
mod tests_2 {
    use super::*;
    #[test]
    fn one_square_1() {
        let input = "
#...#
.....
.....
.....
#...#";
        assert_eq!(1, aoc_algo(true, input));
    }

    #[test]
    fn one_square_rotated_1() {
        let input = "
.#...
....#
.....
#....
...#.";
        assert_eq!(1, aoc_algo(true, input));
    }

    #[test]
    fn one_square_rotated_2() {
        let input = "
..#..
.....
#...#
.....
..#..";
        assert_eq!(1, aoc_algo(true, input));
    }

    #[test]
    fn one_square_rotated_3() {
        let input = "
....#..
.......
#......
.......
......#
.......
..#....";
        assert_eq!(1, aoc_algo(true, input));
    }

    #[test]
    fn six_squares() {
        let input = "
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        assert_eq!(6, aoc_algo(true, input));
    }

    #[test]
    fn six_squares_with_rotations() {
        let input = "
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        assert_eq!(6, aoc_algo(true, input));
    }

    #[test]
    fn five_squares_with_rotations() {
        let input = "
#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(5, aoc_algo(true, input));
    }

    #[test]
    fn squares_with_rotations() {
        let input = "
#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(196, aoc_algo(true, input));
    }

    #[tokio::test]
    async fn day2_part1() {
        assert_eq!(1573, shared::aoc_main("day3", true, aoc_algo).await)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_square_1() {
        let input = "
#...#
.....
.....
.....
#...#";
        assert_eq!(1, aoc_algo(false, input));
    }

    #[test]
    fn one_square_2() {
        let input = "
.#..#
.....
.....
.#..#
.....";
        assert_eq!(1, aoc_algo(false, input));
    }

    #[test]
    fn one_square_3() {
        let input = "
.....
.....
.##..
.##..
.....";
        assert_eq!(1, aoc_algo(false, input));
    }

    #[test]
    fn one_square_4() {
        let input = "
#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(1, aoc_algo(false, input));
    }

    #[test]
    fn two_squares_1() {
        let input = "
#..#
.##.
.##.
#..#";
        assert_eq!(2, aoc_algo(false, input));
    }

    #[test]
    fn two_squares_2() {
        let input = "
#...#
.....
..#.#
.....
#.#.#";
        assert_eq!(2, aoc_algo(false, input));
    }

    #[test]
    fn two_squares_3() {
        let input = "
#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        assert_eq!(2, aoc_algo(false, input));
    }

    #[test]
    fn two_squares_4() {
        let input = "
.##..
.##.#
.....
#.##.
..##.";
        assert_eq!(2, aoc_algo(false, input));
    }

    #[test]
    fn five_squares() {
        let input = "
#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(5, aoc_algo(false, input));
    }

    #[test]
    fn thirty_squares() {
        let input = "
#####
#####
#####
#####
#####";
        assert_eq!(30, aoc_algo(false, input));
    }

    #[tokio::test]
    async fn day2_part1() {
        assert_eq!(355, shared::aoc_main("day3", false, aoc_algo).await)
    }
}
