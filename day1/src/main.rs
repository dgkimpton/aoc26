use std::path::PathBuf;

#[tokio::main]
async fn main() {
    println!("result = {}", aoc_main("day1-1").await)
}

async fn aoc_main(relative_file: &str) -> i64 {
    let input_file = data_folder(relative_file);
    let _input = tokio::fs::read_to_string(&input_file)
        .await
        .expect(&format!("input must exist in {input_file:?}"));

    0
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
}
