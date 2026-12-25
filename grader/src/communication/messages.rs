use std::{borrow::Cow, fmt::Debug};

use serde::{Deserialize, Serialize};

use crate::scoring::IndividualScore;

type CowString = Cow<'static, str>;

#[derive(Debug, Serialize, Deserialize)]
pub struct GenericMessage {
    pub author: CowString,
    pub recipient: Option<CowString>,
    pub subject_id: Option<CowString>,
    pub created_time: Option<CowString>,
    pub content: MessageContent
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
#[serde(rename_all = "snake_case")]
pub enum MessageContent {
    TestResult(TestResult)
}

#[derive(Debug, Deserialize)]
pub struct TestResult {
    test_id: String,
    results: IndividualScore
}
impl Serialize for TestResult {
    fn serialize<S>(&self, _: S) -> Result<S::Ok, S::Error>
    where S: serde::Serializer
    {
        unimplemented!("Serialization of this type is not required for grader")
    }
}