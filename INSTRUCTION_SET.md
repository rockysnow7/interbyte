# Instruction Set

| Instruction | Opcode | Description |
| - | - | - |
| `halt` | 0x00 | Halts the program. |
| `jump` | 0x01 | Pops an int `addr` from the main stack and jumps to that address in the program. |
| `jeq` | 0x02 | Pops an int `addr` from the main stack and jumps to that address in the program if the CMP register shows equals. |
| `jne` | 0x03 | Pops an int `addr` from the main stack and jumps to that address in the program if the CMP register shows not equals. |
| `jlt` | 0x04 | Pops an int `addr` from the main stack and jumps to that address in the program if the CMP register shows less than. |
| `jgt` | 0x05 | Pops an int `addr` from the main stack and jumps to that address in the program if the CMP register shows greater than. |
| `call` | 0x06 | Pushes the current program counter onto the call stack and jumps to the address `addr` in the program. |
| `ret` | 0x07 | Pops the address from the call stack and jumps to it. |
| `<int>` | 0x10 | Pushes int `int` onto the main stack. |
| `dup` | 0x11 | Pushes a copy of the top of the main stack onto the main stack. |
| `discard` | 0x12 | Pops an int from the main stack and discards it. |
| `deref` | 0x13 | Pops an int from the main stack, reads the value at that address in memory, and pushes it onto the main stack. |
| `store` | 0x14 | Pops two ints `value` and `addr` from the main stack, and stores `value` at the address `addr` in memory. |
| `load` | 0x15 | Pops an int `addr` from the main stack, reads the value at that address in memory, and pushes it onto the main stack. |
| `add` | 0x20 | Pops two ints `a` and `b` from the main stack, calculates `a + b`, and pushes the result onto the main stack. |
| `sub` | 0x21 | Pops two ints `a` and `b` from the main stack, calculates `a - b`, and pushes the result onto the main stack. |
| `mul` | 0x22 | Pops two ints `a` and `b` from the main stack, calculates `a * b`, and pushes the result onto the main stack. |
| `div` | 0x23 | Pops two ints `a` and `b` from the main stack, calculates `a // b`, and pushes the result onto the main stack. |
| `cmp` | 0x24 | Pops two ints `a` and `b` from the main stack, compares them, and stores the resulting comparison code* in the CMP register. |
| `print` | 0x30 | Pops an int `addr` from the main stack, reads all the ints from memory starting at `addr` and ending at the next 0 in memory, and prints them to the console as a utf-16 string. |

*A comparison code is a single byte value that represents the result of a comparison. It is defined as follows:

1. The least significant bit is set if `a == b`.
2. The second least significant bit is set if `a < b`.

# Syntax Sugar

A location in program memory may be marked with a label.
A label is defined by a label name followed by a `:`.
A label may be referenced by a `@` followed by the label name.
The assembler will replace all references to a label with the address of the label in program memory.

For example:

```
; print all the characters from 'a' to 'z'
61

start:
dup 0 store ; copy the top of the stack to memory 0
0 print ; and print it

1 add
dup 7b cmp
@start jgt ; jump to @start if 123 > the top of the stack

; else, print '\n' and halt
a 0 store 0 print
halt
```
