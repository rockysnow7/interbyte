# Interbyte

Interbyte is a stack-based VM/bytecode I am using as a simple compiler target.
It is intended to be easy to write an interpreter for and thus can be used to run arbitrary code on arbitrary systems.

## Usage

Assembler:

```bash
cargo run --bin assembler path/to/program.asm
# this will create a path/to/program.bin file
```

Interpreter:

```bash
cargo run --bin interpreter path/to/program.bin
# this will run the program
```

## Instruction Set

See [INSTRUCTION_SET.md](INSTRUCTION_SET.md) for the instruction set.

## VM Design

The VM has:

- a main stack, on which most computation happens
- a call stack, for function calls
- 65,536 words (16-bit words) of RAM, for storing data
- 65,536 words (24-bit words) of ROM, for storing code
- two registers: a program counter (16 bits) and a comparison register (8 bits)

Each instruction is 3 bytes long (1 byte opcode, 2 bytes argument).
