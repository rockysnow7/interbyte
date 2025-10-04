use interbyte::instruction::{Instruction, Int};
use std::collections::HashMap;
use std::env;

#[derive(Debug, Clone)]
struct StackFrame {
    return_address: u16,
}

struct Registers {
    pc: u16,
    cmp: u8,
}

impl Default for Registers {
    fn default() -> Self {
        Self {
            pc: 0,
            cmp: 0,
        }
    }
}

const CMP_EQ_BIT: u8 = 0b00000001;
const CMP_LT_BIT: u8 = 0b00000010;

pub struct Interpreter {
    halted: bool,
    registers: Registers,
    program: Vec<Instruction>,
    memory: HashMap<u16, Int>,
    main_stack: Vec<Int>,
    call_stack: Vec<StackFrame>,
}

impl Interpreter {
    pub fn new(program: Vec<Instruction>) -> Self {
        Self {
            halted: false,
            registers: Registers::default(),
            program,
            memory: HashMap::new(),
            main_stack: Vec::new(),
            call_stack: Vec::new(),
        }
    }

    pub fn dump(&self) {
        println!("Halted: {}", self.halted);
        println!("PC: {}", self.registers.pc);
        println!("CMP: {:#010b}", self.registers.cmp);
        println!("Program: {:#?}", self.program);
        println!("Memory: {:#?}", self.memory);
        println!("Main stack: {:#?}", self.main_stack.iter().rev().collect::<Vec<_>>());
        println!("Call stack: {:#?}", self.call_stack.iter().rev().collect::<Vec<_>>());
    }

    fn mem_set(&mut self, addr: u16, value: Int) {
        self.memory.insert(addr, value);
    }

    fn mem_get(&self, addr: u16) -> Int {
        *self.memory.get(&addr).unwrap_or(&Int(0))
    }

    fn set_cmp(&self, a: Int, b: Int) -> u8 {
        let a = a.as_u16();
        let b = b.as_u16();

        let eq_mask = if a == b { CMP_EQ_BIT } else { 0 };
        let lt_mask = if a < b { CMP_LT_BIT } else { 0 };

        let cmp = 0 | eq_mask | lt_mask;
        cmp
    }

    fn cmp_is_eq(&self) -> bool {
        self.registers.cmp & CMP_EQ_BIT != 0
    }

    fn cmp_is_ne(&self) -> bool {
        self.registers.cmp & CMP_EQ_BIT == 0
    }

    fn cmp_is_lt(&self) -> bool {
        self.registers.cmp & CMP_LT_BIT != 0
    }

    fn cmp_is_gt(&self) -> bool {
        let lt = self.cmp_is_lt();
        let ne = self.cmp_is_ne();

        !lt && ne
    }

    pub fn execute_instruction(&mut self, instruction: &Instruction) {
        // self.dump();
        // println!("Executing instruction: {instruction:?}");
        // println!("\n==========\n");
        match instruction {
            Instruction::Halt => {
                self.halted = true;
                return;
            },
            Instruction::Jump => {
                let addr = self.main_stack.pop().unwrap();
                self.registers.pc = addr.as_u16();
                return;
            },
            Instruction::Jeq => {
                let addr = self.main_stack.pop().unwrap();
                if self.cmp_is_eq() {
                    self.registers.pc = addr.as_u16();
                    return;
                }
            },
            Instruction::Jne => {
                let addr = self.main_stack.pop().unwrap();
                if self.cmp_is_ne() {
                    self.registers.pc = addr.as_u16();
                    return;
                }
            },
            Instruction::Jlt => {
                let addr = self.main_stack.pop().unwrap();
                if self.cmp_is_lt() {
                    self.registers.pc = addr.as_u16();
                    return;
                }
            },
            Instruction::Jgt => {
                let addr = self.main_stack.pop().unwrap();
                if self.cmp_is_gt() {
                    self.registers.pc = addr.as_u16();
                    return;
                }
            },
            Instruction::Call => {
                self.call_stack.push(StackFrame {
                    return_address: self.registers.pc,
                });
                let addr = self.main_stack.pop().unwrap();
                self.registers.pc = addr.as_u16();
                return;
            },
            Instruction::Ret => {
                let addr = self.call_stack.pop().unwrap();
                self.registers.pc = addr.return_address;
            },
            Instruction::Push(value) => self.main_stack.push(*value),
            Instruction::Dup => {
                let value = if let Some(value) = self.main_stack.last() {
                    value
                } else {
                    panic!("Main stack is empty, cannot `dup`");
                };
                self.main_stack.push(*value);
            },
            Instruction::Discard => { self.main_stack.pop(); },
            Instruction::Deref => {
                let address = self.main_stack.pop().unwrap();
                let value = self.mem_get(address.as_u16());
                self.main_stack.push(value);
            },
            Instruction::Store => {
                let addr = self.main_stack.pop().unwrap();
                let value = self.main_stack.pop().unwrap();
                self.mem_set(addr.as_u16(), value);
            },
            Instruction::Load => {
                let addr = self.main_stack.pop().unwrap();
                let value = self.mem_get(addr.as_u16());
                self.main_stack.push(value);
            },
            Instruction::Add => {
                let a = self.main_stack.pop().unwrap();
                let b = self.main_stack.pop().unwrap();
                self.main_stack.push(Int(a.as_u16() + b.as_u16()));
            },
            Instruction::Sub => {
                let a = self.main_stack.pop().unwrap();
                let b = self.main_stack.pop().unwrap();
                self.main_stack.push(Int(a.as_u16() - b.as_u16()));
            },
            Instruction::Mul => {
                let a = self.main_stack.pop().unwrap();
                let b = self.main_stack.pop().unwrap();
                self.main_stack.push(Int(a.as_u16() * b.as_u16()));
            },
            Instruction::Div => {
                let a = self.main_stack.pop().unwrap();
                let b = self.main_stack.pop().unwrap();
                self.main_stack.push(Int(a.as_u16() / b.as_u16()));
            },
            Instruction::Cmp => {
                let a = self.main_stack.pop().unwrap();
                let b = self.main_stack.pop().unwrap();
                self.registers.cmp = self.set_cmp(a, b);
            },
            Instruction::Print => {
                let addr = self.main_stack.pop().unwrap();
                let mut chars = Vec::new();
                let mut current_addr = addr.as_u16();
                loop {
                    let n = self.mem_get(current_addr).as_u16();
                    if n == 0 { break; }
                    chars.push(n);
                    current_addr += 1;
                }
                let s = String::from_utf16(&chars).unwrap();
                print!("{s}");
            },
        }

        self.registers.pc += 1;
    }

    pub fn execute(&mut self) {
        while !self.halted {
            let instruction = self.program[self.registers.pc as usize];
            self.execute_instruction(&instruction);
        }
    }
}

fn decode_program(program_bytes: &[u8]) -> Vec<Instruction> {
    program_bytes
        .chunks(3)
        .map(|chunk| Instruction::from_bytes(&chunk.try_into().unwrap()))
        .collect()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} path/to/program.bin", args[0]);
        std::process::exit(1);
    }
    let input_path = args[1].clone();
    let program_bytes = std::fs::read(&input_path).unwrap();
    let program = decode_program(&program_bytes);

    let mut interpreter = Interpreter::new(program);
    interpreter.execute();
    interpreter.dump();
}
