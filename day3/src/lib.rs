use shared::RefIteratorExtensions;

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

pub fn aoc_algo(is_part_2: bool, program: &str) -> i64 {
    let _is_part_1 = !is_part_2;

    let input = program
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
        .collect::<Vec<Vec<Position>>>();

    let mut squares = 0;

    let rows = input.len();
    let cols = input[0].len();

    for row in 0..rows {
        for col in 0..cols {
            let tree = input[row][col];
            match tree {
                Position::Tree => {
                    let mut i = 1;
                    while row + i < rows && col + i < cols {
                        if input[row + i][col].is_tree()
                            && input[row][col + i].is_tree()
                            && input[row + i][col + i].is_tree()
                        {
                            squares += 1;
                        }
                        i += 1;
                    }
                }
                _ => continue,
            }
        }
    }

    squares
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
        assert_eq!(0, shared::aoc_main("day3", false, aoc_algo).await)
    }
}
