use std::fmt::Display;

use itertools::Itertools;
use shared::RefIteratorExtensions;
// red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).
// r,o,y,g,b,v
// ? can be any

pub fn aoc_algo(is_part_2: bool, input: &str) -> i64 {
    let is_part_1 = !is_part_2;

    if is_part_1 {
        input
            .lines()
            .map(str::trim)
            .into_iter()
            .reject_ref(str::is_empty)
            .map(process_code)
            .sum()
    } else {
        process_code(
            &input
                .lines()
                .map(str::trim)
                .into_iter()
                .reject_ref(str::is_empty)
                .join(""),
        )
    }
}

fn process_code(input: &str) -> i64 {
    let code = Code::new(input);

    let mut possible_codes: Vec<Code> = Vec::new();
    possible_codes.push(Code::new(""));

    while possible_codes[0].len() < code.len() {
        let idx = possible_codes[0].len();

        let possible_instructions = match code.at(idx) {
            b'?' => b"roygbv".to_vec(),
            i => vec![i],
        };

        let mut next_codes = Vec::new();

        for instruction in possible_instructions {
            for old_candidate in possible_codes.clone() {
                // one of these is wasted

                match test_candidate(&code, old_candidate, instruction) {
                    Ok(matched) => {
                        println!("found match : {matched}");
                        return matched.len() as i64;
                    }
                    Err(candidate) => next_codes.push(candidate),
                }
            }
        }

        possible_codes = next_codes;
    }

    code.len() as i64
}

fn test_candidate(code: &Code, candidate: Code, instruction: u8) -> Result<Code, Code> {
    let candidate = candidate.extend(instruction);

    if candidate.generate(code.len()) == *code {
        return Ok(candidate);
    }

    Err(candidate)
}

#[derive(Debug, Clone)]
struct Code {
    code: Vec<u8>,
}
impl Code {
    fn new(code: impl Into<Vec<u8>>) -> Self {
        Self { code: code.into() }
    }
    fn extend(mut self, instruction: u8) -> Self {
        self.code.push(instruction);
        Self { code: self.code }
    }
    fn len(&self) -> usize {
        self.code.len()
    }

    fn generate(&self, target_len: usize) -> Code {
        let generation_count = target_len / self.code.len() + 1;
        let mut generated = self.code.repeat(generation_count);
        generated.truncate(target_len);
        Code::new(generated)
    }

    fn at(&self, instruction_idx: usize) -> u8 {
        self.code[instruction_idx]
    }
}
impl Display for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", str::from_utf8(&self.code).unwrap())
    }
}
impl PartialEq for Code {
    fn eq(&self, other: &Self) -> bool {
        if self.code.len() != other.code.len() {
            return false;
        }
        for i in 0..self.code.len() {
            let left = self.at(i);
            let right = other.at(i);

            if left != right {
                if left != b'?' && right != b'?' {
                    return false;
                }
            }
        }

        true
    }
}

#[cfg(test)]
mod code_equality {
    use super::Code;
    #[test]
    fn empty_is_equal() {
        assert_eq!(Code::new(""), Code::new(""))
    }

    #[test]
    fn lengths_not_equal_is_false() {
        assert_ne!(Code::new("a"), Code::new("aa"))
    }

    #[test]
    fn equal_with_one_replacement() {
        assert_eq!(Code::new("?rv"), Code::new("rrv"));
        assert_eq!(Code::new("?rv"), Code::new("orv"));
        assert_eq!(Code::new("?rv"), Code::new("yrv"));
        assert_eq!(Code::new("?rv"), Code::new("grv"));
        assert_eq!(Code::new("?rv"), Code::new("brv"));
        assert_eq!(Code::new("?rv"), Code::new("vrv"));
    }

    #[test]
    fn equal_with_two_replacements() {
        assert_eq!(Code::new("?r?"), Code::new("rrr"));
        assert_eq!(Code::new("?r?"), Code::new("rro"));
        assert_eq!(Code::new("?r?"), Code::new("rry"));
        assert_eq!(Code::new("?r?"), Code::new("rrg"));
        assert_eq!(Code::new("?r?"), Code::new("rrb"));
        assert_eq!(Code::new("?r?"), Code::new("rrv"));

        assert_eq!(Code::new("?r?"), Code::new("orv"));
        assert_eq!(Code::new("?r?"), Code::new("yrv"));
        assert_eq!(Code::new("?r?"), Code::new("grv"));
        assert_eq!(Code::new("?r?"), Code::new("brv"));
        assert_eq!(Code::new("?r?"), Code::new("vrv"));
    }

    #[test]
    fn not_equal() {
        assert_ne!(Code::new("a?b"), Code::new("a?a"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_match_candidate() {
        let code = Code::new("?rv");

        assert_eq!(
            Err(Code::new("v")),
            test_candidate(&code, Code::new(""), b'v')
        );
        assert_eq!(
            Err(Code::new("rv")),
            test_candidate(&code, Code::new("r"), b'v')
        );

        assert_eq!(
            Ok(Code::new("vr")),
            test_candidate(&code, Code::new("v"), b'r')
        );
        assert_eq!(
            Ok(Code::new("orv")),
            test_candidate(&code, Code::new("or"), b'v')
        );
    }

    #[test]
    fn test1() {
        let input = "o??v???y";
        aoc_algo(false, input);
    }

    #[test]
    fn sample1() {
        let input = "rgbrgbrgbr";
        assert_eq!(3, aoc_algo(false, input))
    }

    #[test]
    fn sample2() {
        let input = "o??v???y";
        assert_eq!(5, aoc_algo(false, input))
    }

    #[test]
    fn sample3() {
        let input = "??bg?v??";
        assert_eq!(4, aoc_algo(false, input))
    }

    #[test]
    fn sample4() {
        let input = "??b?????";
        assert_eq!(1, aoc_algo(false, input))
    }

    #[tokio::test]
    async fn day4_part1() {
        assert_eq!(8064, shared::aoc_main("day4", false, aoc_algo).await)
    }

    #[tokio::test]
    async fn day4_part2() {
        assert_eq!(-1, shared::aoc_main("day4", true, aoc_algo).await)
    }
}
