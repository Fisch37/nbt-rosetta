#!/bin/sh

(
    cd runtimes
    (
        echo "Building Rust runtime"
        cd rust
        cargo build --release > /dev/null 2>&1 || exit 1
        [ -L  './runtime_exec' ] || ln -s 'target/release/rust' './runtime_exec' || exit 1
    ) || exit 1
)

(
    echo "Building Grader"
    cd grader
    cargo build --release > /dev/null 2>&1
)

echo "Running Grader"
grader/target/release/grader
