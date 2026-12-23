# (S)NBT Test Suite
This is a test suite for NBT and SNBT libraries.
It _will contain_ many examples covering all known edge cases
of the two formats.

The suite itself is language independent. Every test case
contains an `input.dat` file, an `input.snbt` file,
and a `README.md` describing the demonstrated test case
as well as providing a syntax tree for the correct interpretation
of the input files.

If your library can parse both NBT and SNBT, you can use one of the
automated test runtime provided in the [runtimes](runtimes) folder
(if one exists for your programming language).

## Contributions
All contributions to this suite are welcome,
be they documentation,
new test cases,
fixes,
or new runtimes.

Provided `input.snbt` files should be formatted in the same manner
as original Minecraft SNBT output.