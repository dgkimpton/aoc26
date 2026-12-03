pub fn aoc_algo(is_part_2: bool, program: &str) -> i64 {
    let is_part_1 = !is_part_2;

    todo!(
        "implement day 3 part {} :: {}",
        if is_part_1 { "1" } else { "2" },
        program
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn day2_part1() {
        assert_eq!(0, shared::aoc_main("day3", false, aoc_algo).await)
    }
}
