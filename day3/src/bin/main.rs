#[tokio::main]
async fn main() {
    println!(
        "result 1 = {}",
        shared::aoc_main("day3", false, day3::aoc_algo).await
    );
    println!(
        "result 2 = {}",
        shared::aoc_main("day3", false, day3::aoc_algo).await
    );
}
