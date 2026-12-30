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
2. segment status (8 bits)
3. segment length in bytes (64 bits, twos-complement, little endian)
4. segment data (8*segment length bits)

The allowed segments and their ordering are strictly defined and any deviation
in sent segments or their order from this standard should be treated
as a runtime error.

### Segment Status
A segment's status indicates whether data for this segment is available
and whether the data is valid. The following status bytes are allowed:

- status=0x00:
  All OK. The data in the segment is valid and no error occurred.
- status=0x01:
  The prerequisites for this segment cannot be met by the library.
  The segment should not hold any data and no error occurred.
- status=0x80:
  The prerequisites are met by the library, but executing the necessary
  code caused some error on the library's side.
  Data may be available in this segment, but its state is undefined.
  The error segment should hold data.

### Segment Types
The following segments and ordering are expected:
1. type=0x01: raw NBT data
  - the byte data produced by serialising the structure first generated
    by reading the NBT input into NBT.
2. type=0x02: SNBT data
  - the SNBT serialised from the structure first generated
    by reading the NBT input.
  - this segment's payload must be UTF-8 encoded.
  - if SNBT serialisation is not supported by the library,
    this segment should have a status of 0x01.
3. type=0x03: NBT SNBT structural equivalence
  - if the structures deserialised from NBT and SNBT are considered
    equivalent by the library, the first byte must have a value of 0xff,
    otherwise it must have a value of 0x00.
  - if either NBT or SNBT deserialisation is not supported by the library,
    this segment's status must be 0x01 and no data should be available.
4. type=0x04: Library errors
  - If at least one segment in this report has a status of 0x80,
    this segment type must contain a UTF-8 encoded string reporting
    the errors that occurred. If multiple errors occurred, all errors
    should be reported in this segment.
  - The formatting of the segment data is deliberately left undefined,
    but runtimes should consider that the string will be displayed,
    so readability is important.
  - This segment should always have a status of 0x00, even if no errors occurred.
    Should an error occur while writing this segment's data, the status may be set
    to 0x80 instead. This will then be treated as a runtime error.

## Criteria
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