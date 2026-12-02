use itertools::*;
use shared::Pipe;

struct Record {
    id: i64,
    count: usize,
}
impl Record {
    fn new((id, count): (i64, usize)) -> Self {
        Self { id, count }
    }
}

pub fn aoc_algo(is_part_2: bool, input: &str) -> i64 {
    input
        .lines()
        .map(str::parse::<i64>)
        .map(Result::unwrap)
        .counts_with_hasher(fxhash::FxBuildHasher::new())
        .into_iter()
        .map(Record::new)
        .k_largest_by(3, |a, b| {
            a.count
                .cmp(&b.count)
                .pipe_if(is_part_2, |order| order.reverse())
        })
        .map(|r| r.id)
        .product()
}

/*
 * cribbed from https://github.com/michel-kraemer/adventofcode-rust/blob/main/2026/day01/src/main.rs
 * for performance comparison
 */
pub fn aoc_algo_mk(is_part_2: bool, input: &str) -> i64 {
    let mut values = input
        .lines()
        .map(str::parse)
        .map(Result::unwrap)
        .collect::<Vec<_>>();

    values.sort_unstable();

    let mut counts = values
        .chunk_by(|a, b| a == b)
        .map(|c| Record::new((c[0], c.len())))
        .collect::<Vec<_>>();

    counts.sort_unstable_by_key(|r| r.count);

    if is_part_2 {
        &counts[0..3]
    } else {
        &counts[counts.len() - 3..]
    }
    .iter()
    .map(|c| c.id)
    .product()
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::aoc_main;

    #[tokio::test]
    async fn sample1() {
        assert_eq!(186276, aoc_main("day1-sample", false, aoc_algo).await)
    }

    #[tokio::test]
    async fn day1_1() {
        assert_eq!(261880080, aoc_main("day1", false, aoc_algo).await)
    }

    #[tokio::test]
    async fn sample2() {
        assert_eq!(193050, aoc_main("day1-sample", true, aoc_algo).await)
    }

    #[tokio::test]
    async fn day1_2() {
        assert_eq!(80366627, aoc_main("day1", true, aoc_algo).await)
    }
}

#[cfg(test)]
mod tests_aoc_algo_michelkraemer {
    use super::*;
    use shared::aoc_main;

    #[tokio::test]
    async fn sample1() {
        assert_eq!(186276, aoc_main("day1-sample", false, aoc_algo_mk).await)
    }

    #[tokio::test]
    async fn day1_1() {
        assert_eq!(261880080, aoc_main("day1", false, aoc_algo_mk).await)
    }

    #[tokio::test]
    async fn sample2() {
        assert_eq!(193050, aoc_main("day1-sample", true, aoc_algo_mk).await)
    }

    #[tokio::test]
    async fn day1_2() {
        assert_eq!(80366627, aoc_main("day1", true, aoc_algo_mk).await)
    }
}
