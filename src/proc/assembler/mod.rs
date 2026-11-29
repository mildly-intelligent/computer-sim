mod tokenize;

#[cfg(test)]
mod test;

#[derive(Debug, PartialEq)]
pub enum Error {
    InvalidWord(String),
    NumericParseError(String),
    HexParseError(String),
    NumericOverflow(String),
    UnknownRegister(String),
    UnknownInstruction(String),
    SyntaxError(tokenize::Token),
    NotAnOperand(tokenize::Token),
    NotAnInstruction(tokenize::Token),
    LabelDoesNotExist(String),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidWord(word) => write!(f, "Unable to parse word '{word}'"),
            Self::NumericParseError(number) => write!(f, "Unable to parse '{number}' as a number"),
            Self::HexParseError(number) => write!(f, "Unable to parse '{number}' as a hexadecimal number"),
            Self::NumericOverflow(number) => write!(f, "'{number}' is outside the 16-bit range"),
            Self::UnknownRegister(reg) => write!(f, "The register '{reg}' does not exist"),
            Self::UnknownInstruction(op) => write!(f, "The instruction '{op}' does not exist"),
            Self::SyntaxError(token) => write!(f, "Token of type '{token:#?}' is out of place"),
            Self::NotAnOperand(token) => write!(f, "Token of type '{token:#?}' is not an operand"),
            Self::NotAnInstruction(token) => write!(f, "Token of type '{token:#?}' is not an instruction"),
            Self::LabelDoesNotExist(lbl) => write!(f, "The label '_{lbl}' does not exist"),
        }
    }
}
impl std::error::Error for Error {}

use std::collections::HashMap;

use tokenize::Token;
use crate::{cpu, proc::InstructionCall};

#[derive(Debug, PartialEq)]
enum Line {
    Call(InstructionCall),
    Label(u8),
    Comment,
    Blank,
}

fn assemble_pass1(tokens: Vec<Token>) -> Result<Vec<Line>, Error> {
    let mut calls = Vec::new();

    for token in tokens {
        match token {
            Token::Op(instruction, operands) => {
                let Token::Instruction(instruction) = *instruction else { Err(Error::NotAnInstruction(*instruction))? };
                let (arg1, arg2) = match *operands {
                    Token::Operands0 =>                                     (None, None),
                    Token::Operands1(arg1) =>                   (Some(*arg1), None),
                    Token::Operands2(arg1, arg2) => (Some(*arg1), Some(*arg2)),
                    _ => Err(Error::NotAnOperand(*operands))?
                };
                let arg1 = if arg1.is_some() {
                    let arg1 = arg1.unwrap();
                    let Token::Operand(operand) = arg1 else { return Err(Error::NotAnOperand(arg1.clone())) };
                    Ok(Some(match *operand {
                        Token::Register(v) => cpu::Value::Reg(v),
                        Token::Address(v) => cpu::Value::Adr(v),
                        Token::Immediate(v) => cpu::Value::Imm(v),
                        Token::Label(v) => cpu::Value::Lbl(v),
                        _ => return Err(Error::NotAnOperand(*operand))
                    }))
                } else { Ok(None) }?;
                let arg2 = if arg2.is_some() {
                    let arg2 = arg2.unwrap();
                    let Token::Operand(operand) = arg2 else { return Err(Error::NotAnOperand(arg2.clone())) };
                    Ok(Some(match *operand {
                        Token::Register(v) => cpu::Value::Reg(v),
                        Token::Address(v) => cpu::Value::Adr(v),
                        Token::Immediate(v) => cpu::Value::Imm(v),
                        Token::Label(v) => cpu::Value::Lbl(v),
                        _ => return Err(Error::NotAnOperand(*operand))
                    }))
                } else { Ok(None) }?;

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

fn assemble_pass2(lines: Vec<Line>) -> Result<Vec<u8>, Error> {
    let mut bytes = Vec::new();

    let mut labels = HashMap::new();

    let mut ip = 0;

    for line in lines {
        match line {
            Line::Label(lbl) => { labels.insert(lbl, ip); },
            Line::Call(mut call) => {
                ip += call.size() as u16;
                if let Some(cpu::Value::Lbl(lbl)) = call.args.0 {
                    call.args.0 = Some(cpu::Value::Imm(*labels.get(&lbl).unwrap()))
                }
                bytes.append(&mut call.as_bytes());
            },
            _ => (),
        }
    }

    Ok(bytes)
}

pub fn assemble(asm: String) -> Result<Vec<u8>, Error> {
    let tokens = tokenize::tokenize(asm)?;
    dbg!(&tokens);
    let pass1 = assemble_pass1(tokens)?;
    let pass2 = assemble_pass2(pass1)?;

    Ok(pass2)
}