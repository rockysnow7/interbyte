#[derive(Debug, Clone, Copy)]
pub enum Instruction {
    /// Halts the program.
    Halt,
    /// Pops an int `addr` from the main stack and jumps to that address in the program.
    Jump,
    /// Pops an int `addr` from the main stack and jumps to that address in the program if the CMP register shows equals.
    Jeq,
    /// Pops an int `addr` from the main stack and jumps to that address in the program if the CMP register shows not equals.
    Jne,
    /// Pops an int `addr` from the main stack and jumps to that address in the program if the CMP register shows less than.
    Jlt,
    /// Pops an int `addr` from the main stack and jumps to that address in the program if the CMP register shows greater than.
    Jgt,
    /// Pushes the current program counter onto the call stack and jumps to the address `addr` in the program.
    Call,
    /// Pops the address from the call stack and jumps to it.
    Ret,
    /// Pushes a value onto the main stack.
    Push(Int),
    /// Pushes a copy of the top of the main stack onto the main stack.
    Dup,
    /// Pops a value from the main stack and discards it.
    Discard,
    /// Pops an int from the main stack, reads the value at that address in memory, and pushes it onto the main stack.
    Deref,
    /// Pops two ints `value` and `addr` from the main stack, and stores `value` at the address `addr` in memory.
    Store,
    /// Pops an int `addr` from the main stack, reads the value at that address in memory, and pushes it onto the main stack.
    Load,
    /// Pops two ints `a` and `b` from the main stack, calculates `a + b`, and pushes the result onto the main stack.
    Add,
    /// Pops two ints `a` and `b` from the main stack, calculates `a - b`, and pushes the result onto the main stack.
    Sub,
    /// Pops two ints `a` and `b` from the main stack, calculates `a * b`, and pushes the result onto the main stack.
    Mul,
    /// Pops two ints `a` and `b` from the main stack, calculates `a // b`, and pushes the result onto the main stack.
    Div,
    /// Pops two ints `a` and `b` from the main stack, compares them, and stores the resulting comparison code in the CMP register.
    Cmp,
    /// Pops an int `addr` from the main stack, reads all the values from memory starting at `addr` and ending at the next 0 in memory, and prints them to the console as a utf-16 string.
    Print,
}

impl Instruction {
    fn opcode_bytes(&self) -> [u8; 1] {
        let byte = match self {
            Self::Halt => 0x00,
            Self::Jump => 0x01,
            Self::Jeq => 0x02,
            Self::Jne => 0x03,
            Self::Jlt => 0x04,
            Self::Jgt => 0x05,
            Self::Call => 0x06,
            Self::Ret => 0x07,
            Self::Push(_) => 0x10,
            Self::Dup => 0x11,
            Self::Discard => 0x12,
            Self::Deref => 0x13,
            Self::Store => 0x14,
            Self::Load => 0x15,
            Self::Add => 0x20,
            Self::Sub => 0x21,
            Self::Mul => 0x22,
            Self::Div => 0x23,
            Self::Cmp => 0x24,
            Self::Print => 0x30,
        };

        [byte]
    }

    fn argument_bytes(&self) -> [u8; 2] {
        match self {
            Self::Push(value) => value.to_bytes(),
            _ => [0x00, 0x00],
        }
    }

    pub fn to_bytes(&self) -> [u8; 3] {
        let opcode_bytes = self.opcode_bytes();
        let argument_bytes = self.argument_bytes();
        let mut bytes = [0x00, 0x00, 0x00];
        bytes[0..=0].copy_from_slice(&opcode_bytes);
        bytes[1..=2].copy_from_slice(&argument_bytes);
        bytes
    }

    pub fn from_bytes(bytes: &[u8; 3]) -> Self {
        let opcode_byte = bytes[0];
        let argument_bytes: [u8; 2] = bytes[1..=2].try_into().unwrap();
        let argument = Int::from_bytes(&argument_bytes);

        match opcode_byte {
            0x00 => Self::Halt,
            0x01 => Self::Jump,
            0x02 => Self::Jeq,
            0x03 => Self::Jne,
            0x04 => Self::Jlt,
            0x05 => Self::Jgt,
            0x06 => Self::Call,
            0x07 => Self::Ret,
            0x10 => Self::Push(argument),
            0x11 => Self::Dup,
            0x12 => Self::Discard,
            0x13 => Self::Deref,
            0x14 => Self::Store,
            0x15 => Self::Load,
            0x20 => Self::Add,
            0x21 => Self::Sub,
            0x22 => Self::Mul,
            0x23 => Self::Div,
            0x24 => Self::Cmp,
            0x30 => Self::Print,
            _ => panic!("Invalid opcode: {opcode_byte:#04x}"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Int(pub u16);

impl Int {
    pub fn to_bytes(&self) -> [u8; 2] {
        self.0.to_be_bytes()
    }

    pub fn from_bytes(bytes: &[u8; 2]) -> Self {
        let value = u16::from_be_bytes(*bytes);
        Self(value)
    }
}

impl Int {
    pub fn as_u16(&self) -> u16 {
        self.0
    }
}
