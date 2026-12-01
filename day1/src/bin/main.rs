#[tokio::main]
async fn main() {
    println!("result 1 = {}", aoc_main("day1", false).await);
    println!("result 2 = {}", aoc_main("day1", true).await)
}

async fn aoc_main(relative_file: &str, is_part_2: bool) -> i64 {
    day::aoc_algo(is_part_2, &shared::read_input_string(relative_file).await)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sample1() {
        assert_eq!(186276, aoc_main("day1-sample", false).await)
    }

    #[tokio::test]
    async fn day1_1() {
        assert_eq!(261880080, aoc_main("day1", false).await)
    }

    #[tokio::test]
    async fn sample2() {
        assert_eq!(193050, aoc_main("day1-sample", true).await)
    }

    #[tokio::test]
    async fn day1_2() {
        assert_eq!(80366627, aoc_main("day1", true).await)
    }
}

#[cfg(test)]
mod tests_aoc_algo_michelkraemer {
    async fn aoc_main(relative_file: &str, is_part_2: bool) -> i64 {
        day::aoc_algo_mk(is_part_2, &shared::read_input_string(relative_file).await)
    }

    #[tokio::test]
    async fn sample1() {
        assert_eq!(186276, aoc_main("day1-sample", false).await)
    }

    #[tokio::test]
    async fn day1_1() {
        assert_eq!(261880080, aoc_main("day1", false).await)
    }

    #[tokio::test]
    async fn sample2() {
        assert_eq!(193050, aoc_main("day1-sample", true).await)
    }

    #[tokio::test]
    async fn day1_2() {
        assert_eq!(80366627, aoc_main("day1", true).await)
    }
}
