/// Splits the text into easy to parse, nested tokens
mod tokenize;

#[cfg(test)]
mod test;

use crate::{internal_prelude::*, proc::InstructionCall};
pub use tokenize::Token;
use crate::proc::InstructionCall as IC;

use std::{collections::HashMap, ops::Deref};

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
impl std::fmt::Display for Line {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Call(instruction_call) => write!(f, "{instruction_call}"),
            Self::Label(_) => write!(f, "New label"),
            Self::Comment => write!(f, "; ..."),
            Self::Blank => write!(f, ""),
        }
    }
}

/// First pass of the assembler
/// 
/// Parses the tokens into individual lines.
/// Also turns [Token::Op]s into an integrated [instruction call](IC) that can be ran on the cpu.
fn assemble_pass1(tokens: Vec<Token>) -> Result<Vec<Line>, AssemblerError> {
    let mut lines = Vec::new();

    for (i, token) in tokens.iter().enumerate() {
        match token.clone() {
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
                    let Token::Operand(operand) = arg1 else { Err(AssemblerError::NotAnOperand(arg1.clone()))? };
                    operand.deref().clone()
                        .try_into()
                        .map_err(|_| AssemblerError::NotAnOperand(*operand.clone()))?
                } else { Arg::None })?;
                let arg2 = Ok(if arg2.is_some() {
                    let arg2 = arg2.unwrap();
                    let Token::Operand(operand) = arg2 else { Err(AssemblerError::NotAnOperand(arg2.clone()))? };
                    operand.deref().clone()
                        .try_into()
                        .map_err(|_| AssemblerError::NotAnOperand(*operand.clone()))?
                } else { Arg::None })?;

                lines.push(Line::Call(IC::try_new(instruction.clone(), arg1, arg2).unwrap()));
            },
            Token::NewLabel(lbl) => lines.push(Line::Label(lbl)),
            Token::Comment => {
                // If the previous token is a newline that means the whole line is a comment
                // If it's the first token and it's a comment that also means it's the entire line
                if matches!(tokens.get(i-1), Some(Token::Newline)) || i == 0 {
                    lines.push(Line::Comment)
                }
            },
            Token::Newline => {
                // If the previous token was also a newline that means it's a blank
                // If there's a newline on the zeroth token that is also blank
                if matches!(tokens.get(i-1), Some(Token::Newline)) || i == 0 {
                    lines.push(Line::Blank)
                }
            },
            _ => continue,
        }
    }

    Ok(lines)
}

/// Second pass of the assembler.
/// 
/// Gets a table of label hashes and positions
fn assemble_pass2(lines: Vec<Line>) -> Result<(HashMap<u64, u16>, Vec<Line>), AssemblerError> {
    let mut labels = HashMap::new();

    let mut ip = 4; // We start at four because the assembler prepends `JMP _start` to the script which is 4 bytes
    for line in &lines {
        match line {
            Line::Call(call) => { ip += call.get_size() as u16; },
            Line::Label(lbl) => { labels.insert(*lbl, ip); },
            _ => (),
        }
        println!("{ip}: {line}");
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