/// Splits the text into easy to parse, nested tokens
mod tokenize;

#[cfg(test)]
mod test;

use crate::{internal_prelude::*, proc::InstructionCall};
pub use tokenize::Token;
use crate::proc::InstructionCall as IC;

use std::collections::HashMap;

/// Possible things a line of code can be
#[derive(Debug, PartialEq)]
pub enum Line {
    /// Instruction call
    Call(IC),
    /// Label creation
    Label(u64),
    /// Comment
    Comment,
    /// Blank line
    Blank,
}

/// First pass of the assembler
/// 
/// Parses the tokens into individual lines.
/// Also turns [Token::Op]s into an integrated [instruction call](IC) that can be ran on the cpu.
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
                        Token::SignedRegister(v) => Arg::RegI(v),
                        Token::Address(v) => Arg::Addr(v),
                        Token::RegisterAddress(v) => Arg::RegAddr(v),
                        Token::Immediate(v) => Arg::Imm(v),
                        Token::SignedImmediate(v) => Arg::ImmI(v),
                        Token::Label(v) => Arg::Lbl(v),
                        _ => return Err(AssemblerError::NotAnOperand(*operand))
                    }
                } else { Arg::None })?;
                let arg2 = Ok(if arg2.is_some() {
                    let arg2 = arg2.unwrap();
                    let Token::Operand(operand) = arg2 else { return Err(AssemblerError::NotAnOperand(arg2.clone())) };
                    match *operand {
                        Token::Register(v) => Arg::Reg(v),
                        Token::SignedRegister(v) => Arg::RegI(v),
                        Token::Address(v) => Arg::Addr(v),
                        Token::RegisterAddress(v) => Arg::RegAddr(v),
                        Token::Immediate(v) => Arg::Imm(v),
                        Token::SignedImmediate(v) => Arg::ImmI(v),
                        Token::Label(v) => Arg::Lbl(v),
                        _ => return Err(AssemblerError::NotAnOperand(*operand))
                    }
                } else { Arg::None })?;

                calls.push(Line::Call(IC::try_new(instruction, arg1, arg2).unwrap()));
            },
            Token::NewLabel(lbl) => calls.push(Line::Label(lbl)),
            Token::Comment => calls.push(Line::Comment),
            Token::InlineComment => (),
            Token::Blank => calls.push(Line::Blank),
            _ => continue,
        }
    }

    Ok(calls)
}

/// Second pass of the assembler.
/// 
/// Gets a table of label hashes and positions
fn assemble_pass2(lines: Vec<Line>) -> Result<(HashMap<u64, u16>, Vec<Line>), AssemblerError> {
    let mut labels = HashMap::new();

    let mut ip = 0;
    for line in &lines {
        match line {
            Line::Call(call) => { ip += call.get_size() as u16; },
            Line::Label(lbl) => { labels.insert(*lbl, ip+4); }, // Add 4 to account for the `JMP _start` line
            _ => (),
        }
    }

    if !labels.contains_key(&0x00000000) { Err(AssemblerError::StartNotFound)? }
    let mut lines = std::collections::VecDeque::from(lines);
    lines.push_front(Line::Call(InstructionCall::try_new(super::IS::JMP, Arg::Lbl(0x00000000), Arg::None)?));

    Ok((labels, lines.into()))
}

/// Third pass of the assembler
/// 
/// Qualifies [Arg::Lbl]s their actual position as [Arg::Imm] and converts to bytes.
fn assemble_pass3((labels, lines): (HashMap<u64, u16>, Vec<Line>)) -> Result<Vec<u8>, AssemblerError> {
    let mut bytes = Vec::new();
    
    for line in lines {
        match line {
            Line::Call(mut call) => {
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

/// Assembles an assembly string into bytes
pub fn assemble(asm: &String) -> Result<Vec<u8>, AssemblerError> {
    debug!("Assembling:\n{asm}");
    let tokens = tokenize::tokenize(asm.clone())?;
    trace!("Token tree:\n{tokens:#?}");
    let pass1 = assemble_pass1(tokens)?;
    let pass2 = assemble_pass2(pass1)?;
    let pass3 = assemble_pass3(pass2)?;
    debug!("Bytes:\n{}", pass3.iter().map(|a| format!("0x{a:02X} ")).collect::<Vec<_>>().join(" "));

    Ok(pass3)
}
pub fn assemble_lines(asm: &String) -> Result<Vec<usize>, AssemblerError> {
    let tokens = tokenize::tokenize(asm.clone())?;
    let pass1 = assemble_pass1(tokens)?;
    let line_lengths = pass1.iter()
        .map(|a| match a {
            Line::Call(ic) => ic.get_size(),
            Line::Label(_) |
            Line::Comment |
            Line::Blank => 0,
        }).collect();
    
    Ok(line_lengths)
}