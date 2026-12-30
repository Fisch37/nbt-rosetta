#![doc = include_str!("../../runtime-specification.md")]

use std::{
    collections::HashMap,
    ops::{BitAnd, BitOr},
};

use derive_more::Display;
use itertools::Itertools;
use strum::{EnumCount, EnumString, VariantArray};

use crate::SmartStringEager;

#[derive(Clone, Copy, Debug, Display, EnumString)]
#[strum(serialize_all = "snake_case")]
pub enum Grade {
    #[display("fail")]
    Fail,
    #[display("pass")]
    Pass,
    #[display("requirements not supported")]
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
impl BitAnd for Grade {
    type Output = Grade;

    fn bitand(self, rhs: Self) -> Self::Output {
        use Grade::*;
        match (self, rhs) {
            (Pass, Pass) => Pass,
            (NotSupported, _) => NotSupported,
            (_, NotSupported) => NotSupported,
            (Fail, _) => Fail,
            (_, Fail) => Fail,
        }
    }
}

#[repr(usize)]
#[derive(Clone, Copy, Debug, Display, EnumCount, VariantArray, EnumString, PartialEq, Eq, Hash)]
#[strum(serialize_all = "snake_case")]
pub enum TestCriterium {
    #[display("NBT matches roundtrip")]
    NbtRoundtrip,
    #[display("SNBT is canonical")]
    SnbtCanonical,
    #[display("SNBT Output is valid")]
    SnbtOutputMatches,
    #[display("SNBT and NBT parsing matches")]
    NbtSnbtMatch,
}

/// The score for all tests on a single version.
#[derive(Clone, Debug, Default)]
pub struct IndividualScore {
    grades: [Option<Grade>; TestCriterium::COUNT],
    error_report: SmartStringEager,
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

    pub fn get_grades(&self) -> impl Iterator<Item = (TestCriterium, Option<Grade>)> {
        TestCriterium::VARIANTS
            .iter()
            .copied()
            .zip(self.grades.iter().copied())
    }

    pub fn set_error_report(&mut self, report: SmartStringEager) {
        self.error_report = report;
    }

    pub fn get_error_report(&self) -> &str {
        &self.error_report
    }

    fn get_error_report_if_not_empty(&self) -> Option<&str> {
        Some(self.error_report.as_str())
            .filter(|x| !x.is_empty())
    }
}
impl BitOr for IndividualScore {
    type Output = IndividualScore;

    fn bitor(self, rhs: Self) -> Self::Output {
        let mut output = IndividualScore::default();
        {
            // Probably wildly overcomplicated piece of code.
            // There may actually be a function for this in the stdlib, I don't remember anymore.

            // Ensure that "second_report" is only Some if "first_report" is Some.
            let (first_report, second_report) = match (
                self.get_error_report_if_not_empty(),
                rhs.get_error_report_if_not_empty()
            ) {
                (None, Some(x)) => (Some(x), None),
                x => x
            };
            if let Some(s) = first_report {
                output.error_report.push_str(s);
            }
            // Since first_report must have been Some, introducing a newline here is always correct.
            if let Some(s) = second_report {
                output.error_report.push('\n');
                output.error_report.push_str(s);
            }
            // Yep, that's right. All that was just to resolve a minor formatting issue.
        }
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
impl BitAnd for IndividualScore {
    type Output = IndividualScore;

    fn bitand(self, rhs: Self) -> Self::Output {
        let mut output = Self::default();
        output.error_report.push_str(&self.error_report);
        output.error_report.push('\n');
        output.error_report.push_str(&rhs.error_report);
        for &criterium in TestCriterium::VARIANTS {
            if let Some(x) = self.get_grade(criterium)
                && let Some(y) = rhs.get_grade(criterium)
            {
                output.mark_criterium(criterium, x & y);
            }
        }
        output
    }
}

/// A version id, which may be the empty string to target the most recent version.
pub type VersionId = SmartStringEager;

/// The combined test score for all versions
#[derive(Debug, Default)]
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

    pub fn add_score(&mut self, version: VersionId, score: IndividualScore) {
        if let Some(current_score) = self.versions.get(&version) {
            panic!(
                "Test for version {version} was executed twice! Is {current_score:?}, would have become {score:?}"
            );
        }
        let _ = self.versions.insert(version, score);
    }
}

type SubjectId = SmartStringEager;
type TestId = SmartStringEager;

/// The combined series of tests run on a single subject
pub struct TestRun {
    pub id: SubjectId,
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

    pub fn by_test(&self) -> impl IntoIterator<Item = (&TestId, &TestScore)> {
        self.tests.iter()
    }

    pub fn by_versions(&self) -> impl IntoIterator<Item = (&VersionId, IndividualScore)> {
        let mut arr: Vec<_> = self
            .tests
            .iter()
            .flat_map(|(k, v)| {
                v.versions
                    .iter()
                    .map(move |(version, score)| (version, k, score))
            })
            .collect();
        arr.sort_by_key(|(v, _, _)| *v);
        arr.into_iter()
            .chunk_by(|(v, _, _)| *v)
            .into_iter()
            .map(|(version_id, group)| {
                (
                    version_id,
                    group
                        .map(|(_, _, score)| score)
                        .cloned()
                        .reduce(IndividualScore::bitand)
                        .unwrap_or_default(),
                )
            })
            // TODO: Remove this damn collect and actually fix the nightmare that is chunk_by
            .collect::<Vec<_>>()
    }
}
