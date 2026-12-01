use itertools::*;
use std::{cmp::Ordering, path::PathBuf};
use tokio::fs::read_to_string;

#[tokio::main]
async fn main() {
    println!("result 1 = {}", aoc_main("day1", false).await);
    println!("result 2 = {}", aoc_main("day1", true).await)
}

async fn aoc_main(relative_file: &str, is_part_2: bool) -> i64 {
    let input_file = data_folder(relative_file);

    aoc_algo(
        is_part_2,
        read_to_string(&input_file)
            .await
            .expect(&format!("input must exist in {input_file:?}")),
    )
}

fn data_folder(relative_path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("can find the workspace")
        .join("input")
        .join(relative_path)
}

fn aoc_algo(is_part_2: bool, input: String) -> i64 {
    input
        .lines()
        .map(str::parse::<i64>)
        .map(Result::unwrap)
        .counts()
        .into_iter()
        .k_largest_by(3, |a, b| {
            if is_part_2 {
                b.1.cmp(&a.1)
            } else {
                a.1.cmp(&b.1)
            }
        })
        .map(|(id, _)| id)
        .product()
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
