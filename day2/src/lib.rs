#[derive(Debug, PartialEq, PartialOrd, Eq, Ord)]
enum Waypoint {
    Red,
    Violet,
    Blue,
    Green,
    Yellow,
    Orange,
}

impl Waypoint {
    pub fn from(b: u8) -> Self {
        match b {
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            _ => panic!("unexpected value for waypoint {}", b as char),
        }
    }

    pub fn distance_to(self, target: &Waypoint) -> i64 {
        match self {
            Waypoint::Red => match target {
                Waypoint::Red => 6,
                Waypoint::Orange => 1,
                Waypoint::Yellow => 2,
                Waypoint::Green => 3,
                Waypoint::Blue => 4,
                Waypoint::Violet => 5,
            },
            Waypoint::Orange => match target {
                Waypoint::Red => 5,
                Waypoint::Orange => 6,
                Waypoint::Yellow => 1,
                Waypoint::Green => 2,
                Waypoint::Blue => 3,
                Waypoint::Violet => 4,
            },
            Waypoint::Yellow => match target {
                Waypoint::Red => 4,
                Waypoint::Orange => 5,
                Waypoint::Yellow => 6,
                Waypoint::Green => 1,
                Waypoint::Blue => 2,
                Waypoint::Violet => 3,
            },
            Waypoint::Green => match target {
                Waypoint::Red => 3,
                Waypoint::Orange => 4,
                Waypoint::Yellow => 5,
                Waypoint::Green => 6,
                Waypoint::Blue => 1,
                Waypoint::Violet => 2,
            },
            Waypoint::Blue => match target {
                Waypoint::Red => 2,
                Waypoint::Orange => 3,
                Waypoint::Yellow => 4,
                Waypoint::Green => 5,
                Waypoint::Blue => 6,
                Waypoint::Violet => 1,
            },
            Waypoint::Violet => match target {
                Waypoint::Red => 1,
                Waypoint::Orange => 2,
                Waypoint::Yellow => 3,
                Waypoint::Green => 4,
                Waypoint::Blue => 5,
                Waypoint::Violet => 6,
            },
        }
    }
}

pub fn aoc_algo(is_part_2: bool, program: &str) -> i64 {
    let mut program = program
        .trim()
        .bytes()
        .map(Waypoint::from)
        .collect::<Vec<_>>(); // zed auto inserts a newline

    if is_part_2 {
        program.sort_unstable();
    }

    let mut current = Waypoint::Red;
    let mut distance_traveled = 0;

    for waypoint in program {
        distance_traveled += current.distance_to(&waypoint);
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
