#![doc = include_str!("../README.md")]

mod harness;
mod libs;

use anyhow::{Context, bail};
pub use anyhow::{Error, Result};
use version_compare::Version;

use crate::{harness::Harness, libs::*};

fn main() -> Result<()> {
    let mut args = std::env::args_os();
    let binary_name = args.next().context("expected binary name in args")?;

    let subcommand = args.next().and_then(|s| s.to_str().map(str::to_owned));
    match subcommand.as_deref() {
        Some("list_libs") => {
            println!(
                "{}",
                [
                    CrabNbtHarness::NAME,
                    Nbt2Harness::NAME,
                    ValenceNbtHarness::NAME
                ]
                .join("\n")
            );
        }
        Some("test") => {
            let lib = args.next().context("expected library name")?;
            let nbt_file = args.next().context("expected nbt file")?;
            let snbt_file = args.next().context("expected snbt file")?;

            let nbt = std::fs::read(nbt_file)?;
            let snbt = std::fs::read_to_string(snbt_file)?;

            match lib.to_str() {
                Some(CrabNbtHarness::NAME) => {
                    CrabNbtHarness::new(Version::from("26.4.1").unwrap()).execute(&snbt, &nbt)
                }
                Some(Nbt2Harness::NAME) => {
                    Nbt2Harness::new(Version::from("26.4.1").unwrap()).execute(&snbt, &nbt);
                }
                Some(ValenceNbtHarness::NAME) => {
                    ValenceNbtHarness::new(Version::from("26.4.1").unwrap()).execute(&snbt, &nbt)
                }
                _ => bail!("unknown library {lib:?}"),
            }
        }
        _ => {
            bail!("{binary_name:?} <list_libs|test <lib> <nbt_file> <snbt_file>>");
        }
    }

    Ok(())
}
