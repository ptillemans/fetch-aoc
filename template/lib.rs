#![cfg_attr(test, feature(test))]
use std::str::FromStr;

#[cfg(test)]
mod test_data;

#[derive(Debug, PartialEq, Eq)]
pub struct InputModel {}

#[derive(thiserror::Error, Debug, PartialEq, Eq)]
pub enum AocError {
    #[error("Error parsing the input")]
    ParseError,
    #[error("No solution found")]
    NoSolution,
}

impl FromStr for InputModel {
    type Err = AocError;

    fn from_str(_s: &str) -> Result<Self, Self::Err> {
        todo!()
    }
}

pub const INPUT: &str = include_str!("../data/input.txt");

pub fn part1(_input: &InputModel) -> Result<String, AocError> {
    Ok("Not implemented".to_string())
}

pub fn part2(_input: &InputModel) -> Result<String, AocError> {
    Ok("Not implemented".to_string())
}

#[cfg(test)]
mod tests {
    extern crate test;
    use super::*;
    use crate::test_data::*;
    use test::Bencher;

    #[test]
    fn test_parse_input() {
        let actual = TEST_INPUT.parse::<InputModel>().unwrap();
        let expected = input_data();

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_part1() {
        let actual = part1(&input_data()).unwrap();
        let expected = "";

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_part2() {
        let actual = part2(&input_data()).unwrap();
        let expected = "";

        assert_eq!(actual, expected);
    }

    #[bench]
    fn bench_parse(b: &mut Bencher) {
        b.iter(|| INPUT.parse::<InputModel>().unwrap())
    }

    #[bench]
    fn bench_part1(b: &mut Bencher) {
        let data = INPUT.parse::<InputModel>().unwrap();
        b.iter(|| part1(&data))
    }

    #[bench]
    fn bench_part2(b: &mut Bencher) {
        let data = INPUT.parse::<InputModel>().unwrap();
        b.iter(|| part2(&data))
    }
}
