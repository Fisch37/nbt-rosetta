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

All messages are encoded as unterminated JSON with the following framing structure:
```json
{
    "author": <runtime/grader name. should be unique across all types of programs>,
    "recipient"?: <runtime/grader name>,
    "subject_id"?: <string. the id of the test subject this message is applicable to if any>,
    "created_time"?: <the local time of message creation in HH:MM:SS format>,
    "content": {
      "type": <string>,
      "payload": <dependent on the message type>
    }
}
```
_fields marked with `?` may be omitted_

Messages with a type unknown to the program should be logged to standard error and
then ignored. This behaviour should always occur, even if a similar or identical
message has already been received.

In the following definitions all previously defined fields except `type`
and `message` will be omitted, unless they are optional in the general
case, but required for the message type.

### Test Results
Runtimes should send test results once for each completed test.
```json
{
    "subject_id": <string>,
    "message": {
        "type": "test_result",
        "payload": {
          "test_id": <string>,
          "results": {
              <version id string>: {
                  <criterium string>: <grade string>
              }
          }
        }
    }
}
```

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