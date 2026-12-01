use itertools::*;

pub fn aoc_algo(is_part_2: bool, input: &str) -> i64 {
    input
        .lines()
        .map(str::parse::<i64>)
        .map(Result::unwrap)
        .counts_with_hasher(fxhash::FxBuildHasher::new())
        .into_iter()
        .k_largest_by(3, |a, b| {
            let count_a = a.1;
            let count_b = b.1;

            let result = count_a.cmp(&count_b);
            if is_part_2 { result.reverse() } else { result }
        })
        .map(|(id, _)| id)
        .product()
}

/*
 * cribbed from https://github.com/michel-kraemer/adventofcode-rust/blob/main/2026/day01/src/main.rs
 * for performance comparison
 */
pub fn aoc_algo_mk(is_part_2: bool, input: &str) -> i64 {
    struct Record {
        id: i64,
        count: usize,
    }

    let mut values = input
        .lines()
        .map(str::parse)
        .map(Result::unwrap)
        .collect::<Vec<_>>();

    values.sort_unstable();

    let mut counts = values
        .chunk_by(|a, b| a == b)
        .map(|c| Record {
            id: c[0],
            count: c.len(),
        })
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
