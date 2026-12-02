fn idx(b: u8) -> usize {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("unexpected value for waypoint {}", b as char),
    }
}

pub fn aoc_algo(is_part_2: bool, program: &str) -> i64 {
    const DISTANCES: [[i64; 6]; 6] = [
        [6, 1, 2, 3, 4, 5],
        [5, 6, 1, 2, 3, 4],
        [4, 5, 6, 1, 2, 3],
        [3, 4, 5, 6, 1, 2],
        [2, 3, 4, 5, 6, 1],
        [1, 2, 3, 4, 5, 6],
    ];

    let mut program = program.trim().bytes().map(idx).collect::<Vec<_>>(); // zed auto inserts a newline

    if is_part_2 {
        const MAX_DISTANCE: [i64; 6] = [1, 6, 5, 4, 3, 2];
        program.sort_by_key(|k| MAX_DISTANCE[*k]);
    }

    let mut current = 0;
    let mut distance_traveled = 0;

    for waypoint in program {
        distance_traveled += DISTANCES[current][waypoint];
        current = waypoint;
    }

    distance_traveled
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
