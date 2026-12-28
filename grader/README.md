# Rosetta Grader
The grader is responsible for launching runtimes, interpreting their results,
and displaying them in a user-friendly format.

The communication happens over standard output
via the [runtime protocol](../runtime-protocol.md).
See that protocol specification for more details.

The environment variable `ROSETTA_VALIDATOR_PORT`
should be set to define the TCP port of NBTCP,
which needs to run in the background to allow this
grader to function.

## Contribution Guide
The grader is delibrately designed to be
easy to read, simple to maintain and expand,
and to be fail-fast.
If an unexpected state is encountered it is
always better to terminate than to risk
falsifying test results.