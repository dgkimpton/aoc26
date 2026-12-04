use shared::RefIteratorExtensions;

pub fn aoc_algo(is_part_2: bool, program: &str) -> i64 {
    let _is_part_1 = !is_part_2;
    0
}

#[cfg(test)]
mod tests_2 {
    use super::*;

    #[tokio::test]
    async fn day4_part1() {
        assert_eq!(-1, shared::aoc_main("day3", false, aoc_algo).await)
    }
    #[tokio::test]
    async fn day4_part2() {
        assert_eq!(-1, shared::aoc_main("day4", false, aoc_algo).await)
    }
}
