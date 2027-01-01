"""
This tool is a helper for manual use of NBTCP,
which is used as the reference implementation
of (S)NBT in this project.

The following script is intended to be run in
an IPython environment such as the Python IDLE.
It includes a set of easy-to-use functions that
allow easy interaction with the reference
implementation.

This script is not intended to be used for
automatic purposes.
"""
NBTCP_ADDRESS = ("localhost", 8000)


from typing import Literal, TextIO, BinaryIO
InputFormat = Literal["nbt"]|Literal["snbt"]

def nbtcp_convert(
    from_: InputFormat,
    to: InputFormat,
    *,
    input: str|bytes|TextIO|BinaryIO|None=None,
    input_file: str|None=None
) -> bytes:
    """
    Requests NBTCP to convert an input from one format into another.

    ## Parameters
    - `from_` the format that the input is in.
      Can be either `"nbt"` or `"snbt`.
    - `to` the format the input should be converted into.
      Can be either `"nbt"` or `"snbt"`.
      Can be the same format as `from_`, in which case
      NBTCP tries to parse the data and raises an error
      if it failed.
    - `input`, `input_file` one of these parameters must
      be specified.
      `input_file` should be used if the input can be found
      in single file, while `input` should be used if the
      input data is already loaded by some other means.
      
      `input` can be a string, a bytes object or a file object.
      `input_file` can only be the path to a file (or left unspecified).
    """
    (input, _) = _load_input(input, input_file, from_)

    s = _open_connection(PARSE_MODE_ID)
    s.send(_format_pair_to_byte(from_, to).to_bytes())
    s.send(len(input).to_bytes(4, "big"))
    s.send(input)
    result = _recv_until_eof(s)
    if not result:
        raise RuntimeError("NBTCP failed to parse input")
    else:
        return result

from sys import stderr
def nbtcp_compare(
    *,
    a: str|bytes|TextIO|BinaryIO|None=None,
    a_file: str|None=None,
    a_format: InputFormat|None=None,
    b: str|bytes|TextIO|BinaryIO=None,
    b_file: str|None=None,
    b_format: InputFormat|None=None
) -> bool:
    (a, a_format) = _load_input(a, a_file, a_format)
    (b, b_format) = _load_input(b, b_file, b_format)
    
    s = _open_connection(COMPARE_MODE_ID)
    s.send(_format_pair_to_byte(a_format, b_format).to_bytes())
    s.send(len(a).to_bytes(4, "big"))
    s.send(len(b).to_bytes(4, "big"))
    s.send(a)
    s.send(b)

    result = _recv_until_eof(s)
    if not result:
        raise RuntimeError("NBTCP failed to parse input")
    if len(result) > 1:
        print("result is unexpectedly large", result, file=stderr)
    return result[0] != 0


##############################################
## Backend tools (not meant for manual use) ##
##############################################
import socket
def _open_connection(mode: int) -> socket.socket:
    s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    s.connect(NBTCP_ADDRESS)
    s.send(mode.to_bytes(1))
    return s
PARSE_MODE_ID = 0x00
COMPARE_MODE_ID = 0x01

def _recv_until_eof(s: socket.socket) -> bytes:
    b = b""
    while True:
        new = s.recv(4096)
        # If no new data could be received
        if not new:
            break
        b += new
    return b

def _load_input(
    input: str|bytes|TextIO|BinaryIO|None,
    input_file: str|None,
    input_format: InputFormat|None
) -> tuple[bytes, InputFormat]:
    # Read input into memory
    if isinstance(input, str):
        input = input.encode()
        input_format = "snbt"
    elif isinstance(input, TextIO):
        input = input.read().encode()
        input_format = "snbt"
    elif isinstance(input, BinaryIO):
        input = input.read()
        input_format = "nbt"
    elif isinstance(input, bytes):
        input_format = "nbt"
    elif input is None:
        assert input_file is not None,\
            'either the "input" or "input_file" argument \
                must be provided to nbtcp_convert'
        input = open(input_file, "br").read()
        assert input_format is not None,\
            '"input_format" must be specified when input_file is used'
    return (input, input_format)

def _format_pair_to_byte(a: InputFormat, b: InputFormat) -> int:
    return _format_to_nibble(a) << 4 | _format_to_nibble(b) & 15

def _format_to_nibble(f: InputFormat) -> int:
    if f == "nbt":
        return 0x0
    elif f == "snbt":
        return 0x1
    else:
        raise ValueError(f"Invalid input format {f}")