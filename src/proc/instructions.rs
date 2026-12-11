use crate::internal_prelude::*;

use InstructionSet as IS;

use std::fmt::Display;

#[derive(Clone)]
struct Instruction {
    instruction: IS,
    name: &'static str,
    opcode: u8,
    args: usize,
}
impl Instruction {
    pub const fn new(instruction: IS, name: &'static str, opcode: u8, args: usize) -> Self {
        Self {
            instruction,
            name,
            opcode,
            args,
        }
    }
}
const FLIPPY_FLOPPY: [Instruction; 22] = [
    Instruction::new(IS::NOP,  "NOP",  0x00, 0),

    Instruction::new(IS::MOV,  "MOV",  0x01, 2),
    Instruction::new(IS::PUSH, "PUSH", 0x02, 1),
    Instruction::new(IS::POP,  "POP",  0x03, 1),
    Instruction::new(IS::CALL, "CALL", 0x04, 1),
    Instruction::new(IS::RET,  "RET",  0x05, 0),
    Instruction::new(IS::INT,  "INT",  0x06, 1),

    Instruction::new(IS::ADD,  "ADD",  0x10, 2),
    Instruction::new(IS::SUB,  "SUB",  0x11, 2),
 // Instruction::new(IS::MUL,  "MUL",  0x12, 2),
 // Instruction::new(IS::DIV,  "DIV",  0x13, 2),
    Instruction::new(IS::REM,  "REM",  0x14, 2),
    Instruction::new(IS::NEG,  "NEG",  0x15, 1),
    Instruction::new(IS::INC,  "INC",  0x16, 1),
    Instruction::new(IS::DEC,  "DEC",  0x17, 1),
    Instruction::new(IS::CMP,  "CMP",  0x18, 2),

    Instruction::new(IS::JMP,  "JMP",  0x20, 1),
    Instruction::new(IS::JE,   "JE",   0x21, 1),
    Instruction::new(IS::JNE,  "JNE",  0x22, 1),
    Instruction::new(IS::JL,   "JL",   0x23, 1),
    Instruction::new(IS::JG,   "JG",   0x24, 1),
    Instruction::new(IS::JZ,   "JZ",   0x25, 1),
    Instruction::new(IS::JO,   "JO",   0x26, 1),

    Instruction::new(IS::HLT,  "HLT",  0xFF, 0),
];

fn by_instruction(instruction: IS) -> Option<Instruction> {
    FLIPPY_FLOPPY.iter().clone()
        .filter(|&a| a.clone().instruction == instruction)
        .nth(0)
        .cloned()
}
fn by_name(name: &str) -> Option<Instruction> {
    FLIPPY_FLOPPY.iter().clone()
        .filter(|&a| a.clone().name == name)
        .nth(0)
        .cloned()
}
fn by_opcode(opcode: u8) -> Option<Instruction> {
    FLIPPY_FLOPPY.iter().clone()
        .filter(|&a| a.clone().opcode == opcode)
        .nth(0)
        .cloned()
}

/// Enumeration of the instruction set
#[derive(Debug, PartialEq, Clone)]
pub enum InstructionSet {
    /// Does nothing
    NOP =  0x00,

    /// Moves `op2` into `op1`
    MOV =  0x01,
    /// Pushes `op1` to the stack
    PUSH = 0x02,
    /// Pops the top of the stack into `op1`
    POP =  0x03,
    /// [Self::JMP] and append source to call stack
    CALL = 0x04,
    /// Returns instruction pointer to the top of the call stack
    RET =  0x05,
    /// Causes an [interrupt](super::interrupts::Interrupt)
    INT =  0x06,

    /// `op1 += op2`
    ADD =  0x10,
    /// `op1 -= op2`
    SUB =  0x11,
    // MUL,
    // DIV,
    /// `op1 %= op2`
    REM =  0x14,
    /// `op1 = -op1`
    NEG =  0x15,
    /// `op1++`
    INC =  0x16,
    /// `op1--`
    DEC =  0x17,
    /// Sets [flags](crate::memory::Flags) according to the relation of `op1` and `op2`
    CMP =  0x18,

    /// Moves instruction pointer to `op1`
    JMP =  0x20,
    /// Moves instruction pointer to `op1` if [EQ](crate::memory::Flags::EQ) is set
    JE =   0x21,
    /// Moves instruction pointer to `op1` if [EQ](crate::memory::Flags::EQ) is *not* set
    JNE =  0x22,
    /// Moves instruction pointer to `op1` if [LT](crate::memory::Flags::LT) is set
    JL =   0x23,
    /// Moves instruction pointer to `op1` if [GT](crate::memory::Flags::GT) is set
    JG =   0x24,
    /// Moves instruction pointer to `op1` if [ZF](crate::memory::Flags::ZF) is set
    JZ =   0x25,
    /// Moves instruction pointer to `op1` if [OF](crate::memory::Flags::OF) is set
    JO =   0x26,

    /// Stops execution
    HLT =  0xFF,
}
impl IS {
    /// Gets the opcode of the instruction
    pub fn get_opcode(self) -> u8 {
        by_instruction(self.clone()).unwrap().opcode
    }

    /// Gets the number of arguments an instruction takes
    pub fn num_args(&self) -> usize {
        by_instruction(self.clone()).unwrap().args
    }
}
impl Display for IS {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = by_instruction(self.clone()).unwrap().name;
        write!(f, "{name}")
    }
}
impl TryFrom<u8> for IS {
    type Error = RuntimeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        let instruction = by_opcode(value)
            .ok_or(RuntimeError::UnknownOpCode(value))?
            .instruction;
        Ok(instruction)
    }
}
impl TryFrom<String> for IS {
    type Error = AssemblerError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let instruction = by_name(&value)
            .ok_or(AssemblerError::UnknownInstruction(value))?
            .instruction;
        Ok(instruction)
    }
}