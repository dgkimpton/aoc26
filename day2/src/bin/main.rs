#[tokio::main]
async fn main() {
    println!(
        "result 1 = {}",
        shared::aoc_main("day2", false, day2::aoc_algo).await
    );
    println!(
        "result 2 = {}",
        shared::aoc_main("day2", false, day2::aoc_algo).await
    );
}
