use std::path::PathBuf;
use tokio::fs::read_to_string;

pub async fn aoc_main(relative_file: &str, is_part_2: bool, algo: fn(bool, &str) -> i64) -> i64 {
    algo(is_part_2, &read_input_string(relative_file).await)
}

pub async fn read_input_string(relative_path: &str) -> String {
    let input_file = data_folder(relative_path);

    read_to_string(&input_file)
        .await
        .unwrap_or_else(|_| panic!("input must exist in {input_file:?}"))
}

pub fn data_folder(relative_path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("can find the workspace")
        .join("input")
        .join(relative_path)
}

pub trait Pipe {
    #[inline(always)]
    fn pipe_if(self, cond: bool, func: impl FnOnce(Self) -> Self) -> Self
    where
        Self: Sized,
    {
        if cond { func(self) } else { self }
    }
}

impl<T: ?Sized> Pipe for T {}
