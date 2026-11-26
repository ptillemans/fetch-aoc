use std::str::FromStr;

#[cfg(test)]
mod test_data;

#[derive(Debug, PartialEq, Eq)]
pub struct InputModel  {
}

#[derive(thiserror::Error, Debug, PartialEq, Eq)]
pub enum AocError {
    #[error("Error parsing the input")]
    ParseError,
    #[error("No solution found")]
    NoSolution
}
        
impl FromStr for InputModel {
    type Err = AocError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::test_data::*;

    #[test]
    fn test_parse_input() {
        let actual = TEST_INPUT.parse::<InputModel>().unwrap();
        let expected = input_data();

        assert_eq!(actual, expected);
    }

}
