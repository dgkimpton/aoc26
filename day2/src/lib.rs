const INDECIES: [usize; 24] = [
    // c, d, e, f, g, h, i, j, k, l, m, n, o, p, q, r, s, t, u, v, w, x, y
    5, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 1, 0, 0, 0, 6, 0, 0, 3,
];

const DISTANCES: [[i64; 6]; 6] = [
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6],
];

pub fn aoc_algo(is_part_2: bool, program: &str) -> i64 {
    // Note: zed auto inserts a newline so have to trim
    let program = program
        .trim()
        .bytes()
        .map(|b| (b - b'b') as usize)
        .map(|o| INDECIES[o] - 1);

    if is_part_2 {
        let program = program.collect::<Vec<_>>();

        calculate_distance(
            program
                .iter()
                .filter(|f| **f == 0)
                .chain(program.iter().filter(|f| **f == 5))
                .chain(program.iter().filter(|f| **f == 4))
                .chain(program.iter().filter(|f| **f == 3))
                .chain(program.iter().filter(|f| **f == 2))
                .chain(program.iter().filter(|f| **f == 1))
                .cloned()
                .into_iter(),
        )
    } else {
        calculate_distance(program)
    }
}

fn calculate_distance<'a>(program: impl Iterator<Item = usize>) -> i64 {
    program
        .fold((0, 0), |acc, w| (w, acc.1 + DISTANCES[acc.0][w]))
        .1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obbvb() {
        assert_eq!(16, aoc_algo(false, "obbvb"))
    }

    #[test]
    fn roygbv() {
        assert_eq!(11, aoc_algo(false, "roygbv"))
    }

    #[test]
    fn vbgyor() {
        assert_eq!(30, aoc_algo(false, "vbgyor"))
    }

    #[test]
    fn vvvvvv() {
        assert_eq!(35, aoc_algo(false, "vvvvvv"))
    }

    #[test]
    fn part2_rybryb() {
        assert_eq!(32, aoc_algo(true, "rybryb"))
    }

    #[test]
    fn part2_vrvbvg() {
        assert_eq!(33, aoc_algo(true, "vrvbvg"))
    }
    #[test]
    fn part2_groovyyoyo() {
        assert_eq!(55, aoc_algo(true, "groovyyoyo"))
    }

    #[test]
    fn part2_roygbvroygbvroygbv() {
        assert_eq!(103, aoc_algo(true, "roygbvroygbvroygbv"))
    }

    #[tokio::test]
    async fn day2_part1() {
        assert_eq!(3577, shared::aoc_main("day2", false, aoc_algo).await)
    }

    #[tokio::test]
    async fn day2_part2() {
        assert_eq!(5947, shared::aoc_main("day2", true, aoc_algo).await)
    }
}
