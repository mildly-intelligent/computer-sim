mod tokenize;

#[cfg(test)]
mod test;

pub use tokenize::Token;
use crate::values::Arg;
use crate::{cpu, proc::InstructionCall};
use crate::error::AssemblerError;

use std::collections::HashMap;

#[derive(Debug, PartialEq)]
enum Line {
    Call(InstructionCall),
    Label(u8),
    Comment,
    Blank,
}

fn assemble_pass1(tokens: Vec<Token>) -> Result<Vec<Line>, AssemblerError> {
    let mut calls = Vec::new();

    for token in tokens {
        match token {
            Token::Op(instruction, operands) => {
                let Token::Instruction(instruction) = *instruction else { Err(AssemblerError::NotAnInstruction(*instruction))? };
                let (arg1, arg2) = match *operands {
                    Token::Operands0 =>                                     (None, None),
                    Token::Operands1(arg1) =>                   (Some(*arg1), None),
                    Token::Operands2(arg1, arg2) => (Some(*arg1), Some(*arg2)),
                    _ => Err(AssemblerError::NotAnOperand(*operands))?
                };
                let arg1 = Ok(if arg1.is_some() {
                    let arg1 = arg1.unwrap();
                    let Token::Operand(operand) = arg1 else { return Err(AssemblerError::NotAnOperand(arg1.clone())) };
                    match *operand {
                        Token::Register(v) => Arg::Reg(v),
                        Token::Address(v) => Arg::Adr(v),
                        Token::Immediate(v) => Arg::Imm(v),
                        Token::Label(v) => Arg::Lbl(v),
                        _ => return Err(AssemblerError::NotAnOperand(*operand))
                    }
                } else { Arg::None })?;
                let arg2 = Ok(if arg2.is_some() {
                    let arg2 = arg2.unwrap();
                    let Token::Operand(operand) = arg2 else { return Err(AssemblerError::NotAnOperand(arg2.clone())) };
                    match *operand {
                        Token::Register(v) => Arg::Reg(v),
                        Token::Address(v) => Arg::Adr(v),
                        Token::Immediate(v) => Arg::Imm(v),
                        Token::Label(v) => Arg::Lbl(v),
                        _ => return Err(AssemblerError::NotAnOperand(*operand))
                    }
                } else { Arg::None })?;

                calls.push(Line::Call(InstructionCall::try_new(instruction, arg1, arg2).unwrap()));
            },
            Token::NewLabel(lbl) => calls.push(Line::Label(lbl)),
            Token::Comment => calls.push(Line::Comment),
            Token::Blank => calls.push(Line::Blank),
            _ => continue,
        }
    }

    Ok(calls)
}

fn assemble_pass2(lines: Vec<Line>) -> Result<Vec<u8>, AssemblerError> {
    let mut bytes = Vec::new();

    let mut labels = HashMap::new();

    let mut ip = 0;

    for line in lines {
        match line {
            Line::Label(lbl) => { labels.insert(lbl, ip); },
            Line::Call(mut call) => {
                ip += call.size() as u16;
                if let Arg::Lbl(lbl) = call.args.0 {
                    call.args.0 = Arg::Imm((*labels.get(&lbl).unwrap()).into())
                }
                bytes.append(&mut call.as_bytes());
            },
            _ => (),
        }
    }

    Ok(bytes)
}

pub fn assemble(asm: String) -> Result<Vec<u8>, AssemblerError> {
    let tokens = tokenize::tokenize(asm)?;
    let pass1 = assemble_pass1(tokens)?;
    let pass2 = assemble_pass2(pass1)?;

    Ok(pass2)
}