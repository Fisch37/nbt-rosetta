#![doc = include_str!("../../runtime-specification.md")]

use std::{collections::HashMap, ops::BitOr};

use strum::{EnumCount, VariantArray};

#[derive(Clone, Copy, Debug)]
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
pub enum TestCriterium {
    /// Whether the library can read a (canonical) NBT file
    /// and produce exactly that file as output.
    /// This should only pass if the output is **an exact byte match**.
    NbtRoundtrip,
    /// Whether the library produces SNBT that matches the canonical SNBT format.
    /// An SNBT string is canonical if it matches the output produced by
    /// Minecraft: Java Edition (on the given version), ignoring whitespace
    /// and without shortening any outputs.
    /// (c. [Test: Long Arrays](../../tests/long_arrays))
    SnbtCanonical,
    /// Whether the library produces valid SNBT, that is SNBT
    /// which is gramatically correct and equivalent to the input.
    ///
    /// TODO: What is the best way to test this?
    ///  Since SNBT is ambiguous this could be tested via Roundtrip
    ///  for each library. In which case this should be renamed to roundtrip.
    ///  Alternately we could produce a REGEX for each SNBT that defines
    ///  the language of all semantically identical SNBT outputs.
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
