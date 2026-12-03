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

pub trait IteratorExtensions: Iterator + Sized {
    fn reject(self, mut predicate: impl FnMut(&Self::Item) -> bool) -> impl Iterator {
        self.filter(move |line| !predicate(line))
    }
}

impl<I: Iterator> IteratorExtensions for I {}

pub trait RefIteratorExtensions<'a, TItem: ?Sized + 'a>:
    Iterator<Item = &'a TItem> + Sized
{
    fn reject_ref(
        self,
        mut predicate: impl FnMut(&'a TItem) -> bool,
    ) -> impl Iterator<Item = &'a TItem> {
        self.filter(move |&line| !predicate(line))
    }
}

impl<'a, TItem: ?Sized + 'a, I: Iterator<Item = &'a TItem>> RefIteratorExtensions<'a, TItem> for I {}
