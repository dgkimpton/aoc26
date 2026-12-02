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
    let is_part_1 = !is_part_2;

    // Note: zed auto inserts a newline so have to trim
    let program = program
        .trim()
        .bytes()
        .map(|b| (b - b'b') as usize)
        .map(|o| INDECIES[o] - 1);

    if is_part_1 {
        program
            .fold((0, 0), |acc, w| (w, acc.1 + DISTANCES[acc.0][w]))
            .1
    } else {
        let mut buckets = [0, 0, 0, 0, 0, 0];
        program.for_each(|v| buckets[v] += 1);

        let mut distance = 0;
        let mut adjustment = 0;
        let mut count = 6;

        for j in [0, 5, 4, 3, 2, 1] {
            count -= 1;

            if buckets[j] > 0 {
                distance += (buckets[j] - adjustment) * 6;
                adjustment = 1; // starts at zero because of the initial 6
            } else {
                adjustment = 1;
                continue;
            };

            let mut idx = count;
            let mut add = 5;
            while idx > 0 {
                if buckets[idx] > 0 {
                    distance += add;
                    break;
                }
                add -= 1;
                idx -= 1;
            }
        }

        distance
    }
}

/*
//         let [reds, oranges, yellows, greens, blues, violets] = buckets;
 * r  rvgyyyoooo
 *    654
 */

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
