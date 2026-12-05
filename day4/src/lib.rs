use shared::RefIteratorExtensions;

pub fn aoc_algo(is_part_2: bool, input: &str) -> i64 {
    let is_part_1 = !is_part_2;

    let codes = input
        .lines()
        .map(str::trim)
        .reject_ref(str::is_empty)
        .map(str::as_bytes);

    if is_part_1 {
        codes.map(process_code).sum()
    } else {
        let as_one_code = codes.flatten().cloned().collect::<Vec<u8>>();
        process_code(&as_one_code)
    }
}

fn process_code(input: &[u8]) -> i64 {
    for len in 1..input.len() {
        let mut pattern = Code::new(&input[0..len]);
        if pattern.can_generate(input) && valid_match_exists(&mut pattern, input) {
            return pattern.len() as i64;
        }
    }

    input.len() as i64
}

fn valid_match_exists(pattern: &mut Code, test: &[u8]) -> bool {
    for i in 0..pattern.len() {
        if pattern.at(i) != b'?' {
            continue;
        }

        if !can_pattern_match(pattern, i, test) {
            return false;
        }
    }

    true
}

fn can_pattern_match(pattern: &mut Code, index: usize, test: &[u8]) -> bool {
    for instruction in b"roygbv" {
        pattern.replace(index, *instruction);
        if pattern.can_generate(test) {
            pattern.replace(index, b'?');
            return true;
        }
    }

    false
}

#[derive(Debug, Clone)]
struct Code {
    code: Vec<u8>,
}
impl Code {
    fn new(code: impl Into<Vec<u8>>) -> Self {
        Self { code: code.into() }
    }

    fn len(&self) -> usize {
        self.code.len()
    }

    fn at(&self, instruction_idx: usize) -> u8 {
        self.code[instruction_idx]
    }

    fn replace(&mut self, index: usize, instruction: u8) {
        *self.code.get_mut(index).unwrap() = instruction;
    }

    fn can_generate(&self, target: &[u8]) -> bool {
        let mut sequence = self.code.iter().cycle();

        for target_b in target {
            let test_b = sequence.next().unwrap();
            if !(target_b == test_b || *target_b == b'?' || *test_b == b'?') {
                return false;
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn questionable() {
        let input = "r???oooy";
        assert_eq!(8, aoc_algo(false, input))
    }
    #[test]
    fn day4_part2_sample() {
        let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!(16, aoc_algo(false, input))
    }

    #[tokio::test]
    async fn day4_part1() {
        assert_eq!(8064, shared::aoc_main("day4", false, aoc_algo).await)
    }

    #[tokio::test]
    async fn day4_part2() {
        assert_eq!(1640, shared::aoc_main("day4", true, aoc_algo).await)
    }
}
