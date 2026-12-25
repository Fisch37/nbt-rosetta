#![doc = include_str!("../../runtime-specification.md")]

use std::{collections::HashMap, ops::BitOr};

use serde::{Deserialize, Serialize, de::Visitor};
use strum::{EnumCount, VariantArray};

#[derive(Clone, Copy, Debug)]
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Grade {
    Fail,
    Pass,
    NotSupported,
}
impl BitOr for Grade {
    type Output = Grade;

    fn bitor(self, rhs: Self) -> Self::Output {
        use Grade::*;
        match (self, rhs) {
            (_, Pass) => Pass,
            (Pass, _) => Pass,
            (NotSupported, NotSupported) => NotSupported,
            (Fail, NotSupported) => Fail,
            (NotSupported, Fail) => Fail,
            (Fail, Fail) => Fail,
        }
    }
}

#[repr(usize)]
#[derive(Clone, Copy, Debug, EnumCount, VariantArray)]
#[derive(PartialEq, Eq, Hash)]
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TestCriterium {
    NbtRoundtrip,
    SnbtCanonical,
    SnbtOutputValid,
    NbtSnbtMatch,
}

/// The score for all tests on a single version.
#[derive(Clone, Debug, Default)]
pub struct IndividualScore {
    grades: [Option<Grade>; TestCriterium::COUNT],
}
impl IndividualScore {
    /// Grade a criterium, panicking if that criterium is already graded.
    pub fn mark_criterium(&mut self, criterium: TestCriterium, grade: Grade) {
        if let Some(old_grade) = self.get_grade(criterium) {
            panic!(
                "Criterium {criterium:?} graded twice! Is {old_grade:?}, would have become {grade:?}"
            )
        }
        self.grades[criterium as usize] = Some(grade);
    }

    pub fn get_grade(&self, criterium: TestCriterium) -> Option<Grade> {
        self.grades[criterium as usize]
    }

    pub fn get_scores(&self) -> impl Iterator<Item = (TestCriterium, Option<Grade>)> {
        TestCriterium::VARIANTS
            .iter()
            .copied()
            .zip(self.grades.iter().copied())
    }
}
impl BitOr for IndividualScore {
    type Output = IndividualScore;

    fn bitor(self, rhs: Self) -> Self::Output {
        let mut output = IndividualScore::default();
        // I'm sure this could be done with some clever mass operation
        for &criterium in TestCriterium::VARIANTS {
            let grade = match (self.get_grade(criterium), rhs.get_grade(criterium)) {
                (None, None) => continue,
                (Some(x), None) => x,
                (None, Some(y)) => y,
                (Some(x), Some(y)) => x | y,
            };
            output.mark_criterium(criterium, grade);
        }
        output
    }
}
impl<'de> Deserialize<'de> for IndividualScore {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where D: serde::Deserializer<'de> 
    {
        struct ScoreVisitor;
        impl<'de> Visitor<'de> for ScoreVisitor {
            type Value = IndividualScore;
        
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a map of test criteria to grades")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
            where
                A: serde::de::MapAccess<'de>,
            {
                let mut score = IndividualScore::default();
                while let Some((criterium, grade)) = map.next_entry()? {
                    score.mark_criterium(criterium, grade);
                }
                Ok(score)
            }
        }
        deserializer.deserialize_map(ScoreVisitor)
    }
}

/// A version id, which may be the empty string to target the most recent version.
pub type VersionId = String;

/// The combined test score for all versions
pub struct TestScore {
    versions: HashMap<VersionId, IndividualScore>,
}
impl TestScore {
    pub fn get_total(&self) -> IndividualScore {
        self.versions
            .values()
            .cloned()
            .reduce(BitOr::bitor)
            .unwrap_or_default()
    }
}

type SubjectId = String;
type TestId = String;

/// The combined series of tests run on a single subject
pub struct TestRun {
    id: SubjectId,
    tests: HashMap<TestId, TestScore>,
}
impl TestRun {
    pub fn empty(id: SubjectId) -> Self {
        Self {
            id,
            tests: HashMap::new(),
        }
    }

    pub fn add_score(&mut self, test: TestId, score: TestScore) {
        // Throwing away the result of insert and testing here
        // may seem silly, but it saves us from having to clone
        // `test` to get it into the panic message
        if self.tests.contains_key(&test) {
            panic!("Test {test} was run twice!")
        }
        let _ = self.tests.insert(test, score);
    }
}
