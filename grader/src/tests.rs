//! Finds out what tests exist and creates a representative structure for them.

use std::{ffi::OsString, io::Result as IoResult, path::{Path, PathBuf}};

use crate::SmartStringEager;


const TEST_DIR: &str = "tests";

pub struct TestGroup {
    pub group_id: SmartStringEager,
    pub tests: Vec<(OsString, Test)>
}
impl TestGroup {
    pub fn discover() -> IoResult<Vec<TestGroup>> {
        let mut out = vec![];
        for test_dir in Path::new(TEST_DIR).read_dir()? {
            let test_dir = test_dir?;
            if !test_dir.file_type()?.is_dir() {
                continue;
            }
            out.push(Self::from_dir(test_dir.path().canonicalize()?)?);
        }
        Ok(out)
    }

    fn from_dir(dir: PathBuf) -> IoResult<Self> {
        Ok(Self {
            group_id: dir.file_name()
                .expect("dir argument to from_dir must be a canonical path")
                .to_str()
                .expect("test group name must be utf8 encoded")
                .into(),
            tests: Test::all_in_dir(&dir)?
        })
    }
}

pub struct Test {
    pub nbt_file: PathBuf,
    pub snbt_file: PathBuf
}
impl Test {
    fn all_in_dir(dir: &Path) -> IoResult<Vec<(OsString, Test)>> {
        todo!()
    }
}
