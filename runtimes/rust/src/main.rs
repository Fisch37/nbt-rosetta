//! Entrypoint for testing your NBT library
use std::path::Path;

type NbtOutput = !;

fn parse_nbt(file: &Path) -> NbtOutput {
    unimplemented!("Write your function to load {file:?} as uncompressed NBT here!")
}

fn parse_snbt(file: &Path) -> NbtOutput {
    unimplemented!("Write your function to load {file:?} as UTF-8 SNBT here!")
}

fn main() {
    todo!()
}