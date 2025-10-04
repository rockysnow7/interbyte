use interbyte::instruction::{Instruction, Int};
use logos::{Lexer, Logos};
use std::{collections::HashMap, env};

fn int_callback<'a>(lex: &mut Lexer<'a, Token<'a>>) -> u16 {
    let slice = lex.slice();
    u16::from_str_radix(slice, 16).unwrap()
}

#[derive(Logos, Debug, PartialEq, Clone)]
#[logos(skip r";[^\n]*|[ \t\n\f]+")]
enum Token<'a> {
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*:")]
    LabelDef(&'a str),
    #[regex(r"@[a-zA-Z_][a-zA-Z0-9_]*")]
    LabelRef(&'a str),
    #[token("halt")]
    Halt,
    #[token("jump")]
    Jump,
    #[token("jeq")]
    Jeq,
    #[token("jne")]
    Jne,
    #[token("jlt")]
    Jlt,
    #[token("jgt")]
    Jgt,
    #[token("call")]
    Call,
    #[token("ret")]
    Ret,
    #[regex(r"[0-9a-fA-F]{1,4}", int_callback)]
    Int(u16),
    #[token("dup")]
    Dup,
    #[token("discard")]
    Discard,
    #[token("deref")]
    Deref,
    #[token("store")]
    Store,
    #[token("load")]
    Load,
    #[token("add")]
    Add,
    #[token("sub")]
    Sub,
    #[token("mul")]
    Mul,
    #[token("div")]
    Div,
    #[token("cmp")]
    Cmp,
    #[token("print")]
    Print,
}

fn do_labels_pass<'a>(tokens: &[Token<'a>]) -> Vec<Token<'a>> {
    // collect all label definitions/addresses
    let mut tokens = tokens.to_vec();
    let mut labels = HashMap::new();
    loop {
        let label_index = tokens.iter().position(|token| matches!(token, Token::LabelDef(_)));
        if let Some(i) = label_index {
            let Token::LabelDef(label) = tokens[i] else { unreachable!() };
            let label = label.to_string().trim_end_matches(':').to_string();
            labels.insert(label, i);
            tokens.remove(i);
            continue;
        }
        break;
    }

    // replace all label references with their addresses
    tokens = tokens.iter().map(|token| {
        if let Token::LabelRef(label) = token {
            let label = label.to_string().trim_start_matches('@').to_string();
            let address = labels.get(&label).unwrap();
            Token::Int(*address as u16)
        } else {
            token.clone()
        }
    }).collect();

    tokens
}

fn asm_to_instructions(asm: &str) -> Vec<Instruction> {
    let lex = Token::lexer(asm);
    let tokens = lex
        .clone()
        .map(|token| {
            token.unwrap_or_else(|_| {
                let span = lex.span();
                let remainder = lex.remainder();
                panic!("Unexpected token: span={:?}, remainder={:?}", span, remainder);
            })
        })
        .collect::<Vec<_>>();
    let tokens = do_labels_pass(&tokens);

    let mut instructions = Vec::new();
    for token in tokens {
        match token {
            Token::LabelDef(_) | Token::LabelRef(_) => unreachable!(),
            Token::Halt => instructions.push(Instruction::Halt),
            Token::Jump => instructions.push(Instruction::Jump),
            Token::Jeq => instructions.push(Instruction::Jeq),
            Token::Jne => instructions.push(Instruction::Jne),
            Token::Jlt => instructions.push(Instruction::Jlt),
            Token::Jgt => instructions.push(Instruction::Jgt),
            Token::Call => instructions.push(Instruction::Call),
            Token::Ret => instructions.push(Instruction::Ret),
            Token::Int(value) => instructions.push(Instruction::Push(Int(value))),
            Token::Dup => instructions.push(Instruction::Dup),
            Token::Discard => instructions.push(Instruction::Discard),
            Token::Deref => instructions.push(Instruction::Deref),
            Token::Store => instructions.push(Instruction::Store),
            Token::Load => instructions.push(Instruction::Load),
            Token::Add => instructions.push(Instruction::Add),
            Token::Sub => instructions.push(Instruction::Sub),
            Token::Mul => instructions.push(Instruction::Mul),
            Token::Div => instructions.push(Instruction::Div),
            Token::Cmp => instructions.push(Instruction::Cmp),
            Token::Print => instructions.push(Instruction::Print),
        }
    }

    instructions
}

fn instructions_to_bytes(instructions: &[Instruction]) -> Vec<u8> {
    instructions.iter().map(|instruction| instruction.to_bytes()).flatten().collect()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} path/to/program.asm", args[0]);
        std::process::exit(1);
    }
    let input_path = args[1].clone();
    let input = std::fs::read_to_string(&input_path).unwrap();
    let instructions = asm_to_instructions(&input);
    let bytes = instructions_to_bytes(&instructions);
    let output_path = input_path.replace(".asm", ".bin");
    std::fs::write(&output_path, bytes).unwrap();
}
