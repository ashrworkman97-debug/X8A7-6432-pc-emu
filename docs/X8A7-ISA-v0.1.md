# X8A7 Instruction Set Architecture — Draft 0.1

**Status:** Initial working draft. These choices are the starting foundation and can be revised before the ISA is treated as stable.

## Machine model

- Two native modes: **X8A7-32** (32-bit words) and **X8A7-64** (64-bit words).
- 32 integer general-purpose registers, named `r0` through `r31`.
- `r0` is hardwired to zero. Writes to it are ignored.
- The program counter (PC) is a byte address and begins at address zero.
- Instructions are fixed-width 32-bit words.
- Instruction words and data words are little-endian.
- Instructions must begin at a four-byte-aligned address.
- General registers hold the native word width. In X8A7-32, arithmetic results are truncated to 32 bits.
- Virtual RAM is supplied to the CPU by the machine layer. An invalid memory access is reported as a CPU fault.

## Instruction word layouts

All instruction words are 32 bits. The six most significant bits contain the opcode.

### Register format (R)

`opcode[6] | destination[5] | source-a[5] | source-b[5] | reserved[11]`

Used by MOV and register-register arithmetic/logical instructions.

### Immediate format (I21)

`opcode[6] | destination[5] | signed-immediate[21]`

MOVI sign-extends the 21-bit immediate to the processor's native word width. MOVHI sign-extends the same immediate, shifts it left by 16 bits, and writes the result to the destination register. MOVHI is intended to construct addresses that do not fit in one MOVI.

### Memory format (M)

`opcode[6] | register[5] | base-register[5] | signed-byte-offset[16]`

The effective address is `base-register + sign-extended offset`. LOADW reads one native word; STOREW writes one native word.

### Unconditional branch format (J)

`opcode[6] | signed-byte-offset[26]`

JUMP adds the signed byte offset to the PC after it has advanced past the current instruction.

### Conditional branch format (B)

`opcode[6] | tested-register[5] | reserved[5] | signed-byte-offset[16]`

JUMP-ZERO and JUMP-NOT-ZERO compare the selected register with zero. Their offset is also relative to the next instruction.

All branch targets must be four-byte aligned.

## Draft opcode table

| Opcode | Mnemonic | Meaning |
|---:|---|---|
| 0x00 | NOP | No operation |
| 0x01 | HALT | Stop the processor |
| 0x02 | MOVI | Move signed 21-bit immediate into a register |
| 0x03 | MOV | Copy one register to another |
| 0x04 | ADD | Native-width addition |
| 0x05 | SUB | Native-width subtraction |
| 0x06 | AND | Bitwise AND |
| 0x07 | OR | Bitwise OR |
| 0x08 | XOR | Bitwise XOR |
| 0x09 | LOADW | Load one native word from RAM |
| 0x0A | STOREW | Store one native word to RAM |
| 0x0B | JUMP | Unconditional PC-relative branch |
| 0x0C | JUMP-ZERO | Branch if the tested register is zero |
| 0x0D | JUMP-NOT-ZERO | Branch if the tested register is not zero |\n| 0x0E | MOVHI | Load a signed 21-bit immediate shifted left by 16 bits |

## Flags

The initial status flags are:

- **Z (zero):** result is zero.
- **N (negative):** top bit of the native-width result is set.
- **C (carry):** ADD sets it on carry-out; SUB sets it when no borrow occurs.
- **V (overflow):** signed arithmetic overflow.

ADD and SUB update all four flags. AND, OR, and XOR update Z and N and clear C and V. MOV, MOVI, LOADW, STOREW, branches, NOP, and HALT leave the flags unchanged.

## Not implemented yet

This first draft does not define interrupts, privilege levels, floating-point instructions, vector operations, memory-mapped I/O, virtual devices, an assembler, or an operating system ABI. Those should be added deliberately as the design grows.
