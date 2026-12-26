//! Finds out what tests exist and creates a representative structure for them.

use std::{
    collections::HashMap,
    ffi::OsString,
    io::Result as IoResult,
    path::{Path, PathBuf},
};

use crate::SmartStringEager;

const TEST_DIR: &str = "tests";

pub struct TestGroup {
    pub group_id: SmartStringEager,
    pub tests: Vec<(OsString, Test)>,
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
            group_id: dir
                .file_name()
                .expect("dir argument to from_dir must be a canonical path")
                .to_str()
                .expect("test group name must be utf8 encoded")
                .into(),
            tests: Test::all_in_dir(&dir)?,
        })
    }
}

pub struct Test {
    pub nbt_file: PathBuf,
    pub snbt_file: PathBuf,
}
impl Test {
    fn all_in_dir(dir: &Path) -> IoResult<Vec<(OsString, Test)>> {
        let mut map: HashMap<OsString, (Option<PathBuf>, Option<PathBuf>)> = HashMap::new();

        for entry in std::fs::read_dir(dir)?.filter_map(Result::ok) {
            if !entry.file_type().is_ok_and(|t| t.is_file()) {
                continue;
            }

            let path = entry.path();

            let Some(name) = path.file_stem() else {
                continue;
            };

            match path.extension().and_then(|ext| ext.to_str()) {
                Some("dat" | "nbt") => {
                    if let Some((nbt, _)) = map.get_mut(name) {
                        *nbt = Some(path);
                    } else {
                        map.insert(name.to_os_string(), (Some(path), None));
                    }
                }
                Some("snbt") => {
                    if let Some((_, snbt)) = map.get_mut(name) {
                        *snbt = Some(path);
                    } else {
                        map.insert(name.to_os_string(), (None, Some(path)));
                    }
                }
                _ => {}
            }
        }

        Ok(map
            .into_iter()
            .filter_map(|(path, (nbt, snbt))| {
                nbt.and_then(|nbt_file| {
                    snbt.map(|snbt_file| {
                        (
                            path,
                            Test {
                                nbt_file,
                                snbt_file,
                            },
                        )
                    })
                })
            })
            .collect())
    }
}
