use derive_more::{Display, Error, From};

use crate::scoring::IndividualScore;

#[derive(Debug, From, Display, Error)]
pub enum ParseError {
    #[display("Test result is malformed")]
    Malformed,
    #[from]
    StrumParseFail(strum::ParseError),
}

pub fn parse_test_result_output(s: &str) -> Result<IndividualScore, ParseError> {
    let s = s.trim_end();
    let mut score = IndividualScore::default();
    for segment in s.split(",") {
        let (criterium_str, grade_str) = segment.split_once("=").ok_or(ParseError::Malformed)?;
        score.mark_criterium(criterium_str.parse()?, grade_str.parse()?);
    }
    Ok(score)
}
