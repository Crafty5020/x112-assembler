# X112 assembler format

The assembler writes one relocatable `.xobj` file per source file. The separate
`linker.py` combines object files and writes a flat `.x112` byte image.

## Instruction encoding

All multi-byte values are little-endian. The selected `.mode` determines the
opcode, immediate, and address width; the mode must be a power of two of at
least 16 bits.

Each instruction is encoded as:

1. The opcode value in `mode / 8` bytes.
2. One byte containing the operand count.
3. One record per operand: one tag byte followed by its payload.

The tag byte uses the spreadsheet's 3-bit code in its low bits:

| Operand | Tag | Payload |
| --- | ---: | --- |
| Register, destination, or source register | `000` | Register code in one byte |
| Immediate | `010` | Mode-width unsigned value |
| Memory at an absolute address | `011` | Mode-width address |
| Memory through a register | `100` | Register code in one byte |
| Address/label | `101` | Mode-width absolute address |

General registers are numbered `R0` through `R47`; special-register codes are
from the register spreadsheet. Label addresses are absolute and are patched by
the linker.

## Object container

An `.xobj` file starts with the 8-byte magic `X112OBJ\0`, a little-endian
16-bit version (`1`), and a little-endian 32-bit payload length. The payload is
UTF-8 JSON containing the mode, ring, section bytes (hex encoded), symbols, and
relocations. This makes the object container binary and versioned while keeping
its contents inspectable during early development.

The linker lays out `.text`, `.data`, then `.bss`, applies relocations, and
emits a flat image. A section's maximum `.align` requirement is retained in
the object file and honored when the linker places relocatable sections.
`.org` sets an absolute section origin; `.align` and `.res` fill with zero
bytes.
