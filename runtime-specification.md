# Runtime Specification
Runtimes receive a list of the tests they should run through their command line arguments.

Each test is a folder as an OS-dependent absolute path. The structure of those folders is
defined in the [test layout specification](test-layout-specification.md).
A runtime should run all available tests in the folder and return their results
according to the protocol defined below:

## Runtime Protocol
The grader and runtimes communicate over their standard output / standard input channel.
For this reason any debug messages sent by the runtimes must be on the standard error
channel.

A single execution of a runtime runs a single test variant on a single library.
Most of the evaluation is performed by the grader so runtimes mostly need to
perform serialisation and deserialisation.
The output of a runtime is split into segments, which are to be in the following
binary format:
1. segment type (8 bits)
2. segment length in bytes (64 bits, twos-complement, little endian)
3. segment data (8*segment length bits)

The allowed segments and their ordering are strictly defined and any deviation
in sent segments or their order from this standard should be treated
as a runtime error. The following segments and ordering are expected:

1. type=0x01: raw NBT data
  - the byte data produced by serialising the structure first generated
    by reading the NBT input into NBT.
2. type=0x02: SNBT data
  - the SNBT serialised from the structure first generated
    by reading the NBT input.
  - this segment's payload must be UTF-8 encoded.
  - if SNBT serialisation is not supported by the library,
    this segment should have a length of 0.
3. type=0x03: NBT SNBT structural equivalence
  - if the structures deserialised from NBT and SNBT are considered
    equivalent by the library, the first byte must have a value of 0xff,
    otherwise it must have a value of 0x00.
  - if either NBT or SNBT deserialisation is not supported by the library,
    must have a length of 0. Otherwise, the length must be 1.
    

### Criteria
Criteria are the aspects of a single test. In the course of a test all
applicable criteria must be checked and a grade for each of these
criteria must be set.

The following criteria exist:
- NBT Roundtrip (`nbt_roundtrip`):
  Whether the library can read a (canonical) NBT file
  and produce exactly that file as output.
  This should only pass if the output is **an exact byte match**.
- SNBT Canonical (`snbt_canonical`):
  Whether the library produces SNBT that matches the canonical SNBT format.
  An SNBT string is canonical if it matches the output produced by
  Minecraft: Java Edition (on the given version), ignoring whitespace
  and without shortening any outputs.
  (c. [Test: Long Arrays](tests/long_arrays))
- SNBT Output Valid (`snbt_output_valid`):
  Whether the library produces valid SNBT, that is SNBT
  which is gramatically correct and equivalent to the input.
  TODO: What is the best way to test this?
   Since SNBT is ambiguous this could be tested via Roundtrip
   for each library. In which case this should be renamed to roundtrip.
   Alternately we could produce a REGEX for each SNBT that defines
   the language of all semantically identical SNBT outputs.
- NBT and SNBT Match (`nbt_snbt_match`):
  Whether the produced results for NBT and SNBT are equivalent.
  When an NBT and SNBT result are considered equivalent is
  dependent on the subject, but the outputs must only be
  equivalent if they are semantically identical.
  
  Care must be taken to implement this criterium in a way
  that is neither overly restrictive, nor overly lenient.


### Grades
The existing grades are `pass`, `fail`, and `not_supported`.
`not_supported` should be set whenever the prerequisites for
the tested criterium cannot be met by the tested library.