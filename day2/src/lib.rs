pub fn aoc_algo(is_part_2: bool, input: &str) -> i64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::aoc_main;

    #[tokio::test]
    async fn sample1() {
        assert_eq!(0, aoc_main("day2-sample", false, aoc_algo).await)
    }
}
