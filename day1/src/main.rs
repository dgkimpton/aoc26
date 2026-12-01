use itertools::*;
use std::path::PathBuf;

#[tokio::main]
async fn main() {
    println!("result = {}", aoc_main("day1-1").await)
}

async fn aoc_main(relative_file: &str) -> i64 {
    let input_file = data_folder(relative_file);
    let input = tokio::fs::read_to_string(&input_file)
        .await
        .expect(&format!("input must exist in {input_file:?}"));

    input
        .lines()
        .into_iter()
        .map(str::parse::<i64>)
        .map(|v| v.expect("each value should be a number"))
        .counts_by(|id| id)
        .into_iter()
        .sorted_by(|(_, count_a), (_, count_b)| count_b.cmp(&count_a))
        .take(3)
        .fold(1, |acc, (id, _)| acc * id)
}

fn data_folder(relative_path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("can find the workspace")
        .join("input")
        .join(relative_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn sample1() {
        assert_eq!(186276, aoc_main("day1-sample1").await)
    }
    #[tokio::test]
    async fn day1_1() {
        assert_eq!(261880080, aoc_main("day1-1").await)
    }
}
