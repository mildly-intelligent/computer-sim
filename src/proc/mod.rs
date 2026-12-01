/// Code for the assembler
pub mod assembler;

use std::fmt::Display;

use crate::error::{AssemblerError, RuntimeError};
use crate::cpu::{Cpu, Value, Value16};

/// The argument(s) to an instruction. Stores 0/1/2 values.
#[derive(Debug, Clone, PartialEq)]
pub struct Args(pub Option<Value>, pub Option<Value>);
impl Args {
    /// Tries to create a new value. Will fail if one tries to set `arg2` but not `arg1`
    /// ## Example
    /// ```should_panic
    /// computer::proc::Args::try_new(None, Some(computer::cpu::Value::Imm(0))).unwrap();
    /// ```
    pub fn try_new(arg1: Option<Value>, arg2: Option<Value>) -> Result<Self, ()> {
        if arg1.is_none() && arg2.is_some() {
            Err(())
        } else {
            Ok(Self(arg1, arg2))
        }
    }

    /// Gets the number of arguments in the group.
    /// ## Example
    /// ```
    /// let args = computer::proc::Args::try_new(Some(computer::cpu::Value::Imm(0)), None).unwrap();
    /// assert_eq!(args.num(), 1);
    /// ```
    pub fn num(&self) -> usize {
        [&self.0, &self.1].iter()
            .cloned()
            .flatten()
            .count()
    }

    /// Gets the types of the two arguments as a 4-bit chunk
    /// ## Example
    /// ```
    /// let args = computer::proc::Args::try_new(Some(computer::cpu::Value::Imm(0)), Some(computer::cpu::Value::Reg(0))).unwrap();
    /// assert_eq!(args.get_types(), 0b1101);
    /// ```
    pub fn get_types(&self) -> u8 {
        let a: u8 = match &self.0 {
            None => 0b00,
            Some(value) => match value {
                Value::Reg(_) => 0b01,
                Value::Adr(_) => 0b10,
                Value::Lbl(_)  |
                Value::Imm(_) => 0b11,
            }
        };
        let b: u8 = match &self.1 {
            None => 0b00,
            Some(value) => match value {
                Value::Reg(_) => 0b01,
                Value::Adr(_) => 0b10,
                Value::Lbl(_)  |
                Value::Imm(_) => 0b11,
            }
        };

        (a << 2) + b
    }

    pub fn size(&self) -> usize {
        (match self.get_types() & 0b1100 {
            0b0000 => 0,
            0b0100 => 1,
            0b1000  |
            0b1100 => 2,
            _ => panic!("unreachable"),
        }) + 
        match self.get_types() & 0b0011 {
            0b0000 => 0,
            0b0001 => 1,
            0b0010  |
            0b0011 => 2,
            _ => panic!("unreachable"),
        }
    }
}
impl<'a> Into<(Option<(u8, u8)>, Option<(u8, u8)>)> for Args {
    fn into(self) -> (Option<(u8, u8)>, Option<(u8, u8)>) {
        (
            self.0
                .and_then(|a| Some(Value16::from(&a)))
                .and_then(|a| Some((a.low, a.high))),
            self.1
                .and_then(|a| Some(Value16::from(&a)))
                .and_then(|a| Some((a.low, a.high))),
        )
    }
}

/// Enumeration of the instruction set
#[derive(Debug, PartialEq, Clone)]
pub enum Instruction {
    DEC =  0x00,
    HLT =  0x01,
    INC =  0x02,
    NOP =  0x03,
    POP =  0x04,
    RCR =  0x05,
    RCL =  0x06,
    ROR =  0x07,
    ROL =  0x08,
    ADC =  0x09,
    ADD =  0x0A,
    AND =  0x0B,
    DIV =  0x0C,
    JMP =  0x14,
    MUL =  0x0D,
    NOT =  0x0E,
    OR =   0x0F,
    PUSH = 0x10,
    SUB =  0x11,
    XOR =  0x12,
    MOV =  0x13,
}
impl Instruction {
    pub fn get_opcode(self) -> u8 {
        self as isize as u8
    }

    pub fn num_args(self) -> u8 {
        match self {
            Self::DEC  |
            Self::HLT  |
            Self::INC  |
            Self::NOP  |
            Self::POP  |
            Self::RCR  |
            Self::RCL  |
            Self::ROR  |
            Self::ROL => 0,
            Self::ADC  |
            Self::ADD  |
            Self::AND  |
            Self::DIV  |
            Self::JMP  |
            Self::MUL  |
            Self::NOT  |
            Self::OR   |
            Self::PUSH |
            Self::SUB  |
            Self::XOR => 1,
            Self::MOV => 2,
        }
    }

    pub fn get_func(self) -> fn(&mut Cpu, Args) {
        match self {
            Self::ADC => Cpu::ADC,
            Self::ADD => Cpu::ADD,
            Self::AND => Cpu::AND,
            Self::DEC => Cpu::DEC,
            Self::DIV => Cpu::DIV,
            Self::HLT => Cpu::HLT,
            Self::INC => Cpu::INC,
            Self::JMP => Cpu::JMP,
            Self::MOV => Cpu::MOV,
            Self::MUL => Cpu::MUL,
            Self::NOP => Cpu::NOP,
            Self::NOT => Cpu::NOT,
            Self::OR => Cpu::OR,
            Self::POP => Cpu::POP,
            Self::PUSH => Cpu::PUSH,
            Self::RCR => Cpu::RCR,
            Self::RCL => Cpu::RCL,
            Self::ROR => Cpu::ROR,
            Self::ROL => Cpu::ROL,
            Self::SUB => Cpu::SUB,
            Self::XOR => Cpu::XOR,
        }
    }
}
impl Display for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let instruction = match self {
            Self::ADC => "ADC",
            Self::ADD => "ADD",
            Self::AND => "AND",
            Self::DEC => "DEC",
            Self::DIV => "DIV",
            Self::HLT => "HLT",
            Self::INC => "INC",
            Self::JMP => "JMP",
            Self::MOV => "MOV",
            Self::MUL => "MUL",
            Self::NOP => "NOP",
            Self::NOT => "NOT",
            Self::OR => "OR",
            Self::POP => "POP",
            Self::PUSH => "PUSH",
            Self::RCR => "RCR",
            Self::RCL => "RCL",
            Self::ROR => "ROR",
            Self::ROL => "ROL",
            Self::SUB => "SUB",
            Self::XOR => "XOR",
        };
        write!(f, "{}", instruction)
    }
}
impl TryFrom<u8> for Instruction {
    type Error = RuntimeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x00 => Ok(Self::DEC),
            0x01 => Ok(Self::HLT),
            0x02 => Ok(Self::INC),
            0x03 => Ok(Self::NOP),
            0x04 => Ok(Self::POP),
            0x05 => Ok(Self::RCR),
            0x06 => Ok(Self::RCL),
            0x07 => Ok(Self::ROR),
            0x08 => Ok(Self::ROL),
            0x09 => Ok(Self::ADC),
            0x0A => Ok(Self::ADD),
            0x0B => Ok(Self::AND),
            0x0C => Ok(Self::DIV),
            0x14 => Ok(Self::JMP),
            0x0D => Ok(Self::MUL),
            0x0E => Ok(Self::NOT),
            0x0F => Ok(Self::OR),
            0x10 => Ok(Self::PUSH),
            0x11 => Ok(Self::SUB),
            0x12 => Ok(Self::XOR),
            0x13 => Ok(Self::MOV),
            _ => Err(RuntimeError::UnknownOpCode(value))
        }
    }
}
impl TryFrom<String> for Instruction {
    type Error = AssemblerError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.to_uppercase().as_str() {
            "DEC" => Ok(Self::DEC),
            "HLT" => Ok(Self::HLT),
            "INC" => Ok(Self::INC),
            "NOP" => Ok(Self::NOP),
            "POP" => Ok(Self::POP),
            "RCR" => Ok(Self::RCR),
            "RCL" => Ok(Self::RCL),
            "ROR" => Ok(Self::ROR),
            "ROL" => Ok(Self::ROL),
            "ADC" => Ok(Self::ADC),
            "ADD" => Ok(Self::ADD),
            "AND" => Ok(Self::AND),
            "DIV" => Ok(Self::DIV),
            "JMP" => Ok(Self::JMP),
            "MUL" => Ok(Self::MUL),
            "NOT" => Ok(Self::NOT),
            "OR" => Ok(Self::OR),
            "PUSH" => Ok(Self::PUSH),
            "SUB" => Ok(Self::SUB),
            "XOR" => Ok(Self::XOR),
            "MOV" => Ok(Self::MOV),
            _ => Err(AssemblerError::UnknownInstruction(value.to_uppercase()))
        }
    }
}

/// A struct containing a function call
#[derive(Debug, PartialEq)]
pub struct InstructionCall {
    /// The instruction to call
    pub instruction: Instruction,
    /// The operands to call it with
    pub args: Args,
}
impl InstructionCall {
    /// Tries to create a new call, will return [Err] for the same reasons as [Args::try_new]
    pub fn try_new(instruction: Instruction, arg1: Option<Value>, arg2: Option<Value>) -> Result<Self, ()> {
        Ok(Self {
            instruction,
            args: Args::try_new(arg1, arg2)?,
        })
    }

    /// Gets the byte string for the full call
    pub fn as_bytes(&self) -> Vec<u8> {
        let (arg1, arg2) = &self.args.clone().into();
        let mut bytes = vec![self.instruction.clone().get_opcode(), self.args.get_types()];
        match self.args.num() {
            0 => (),
            1 => {
                if let Value::Reg(reg) = self.args.0.clone().unwrap() {
                    bytes.push(reg);
                } else {
                    bytes.push(arg1.unwrap().0);
                    bytes.push(arg1.unwrap().1);
                }
            },
            2 => {
                if let Value::Reg(reg) = self.args.0.clone().unwrap() {
                    bytes.push(reg);
                } else {
                    bytes.push(arg1.unwrap().0);
                    bytes.push(arg1.unwrap().1);
                }
                if let Value::Reg(reg) = self.args.1.clone().unwrap() {
                    bytes.push(reg);
                } else {
                    bytes.push(arg2.unwrap().0);
                    bytes.push(arg2.unwrap().1);
                }
            },
            _ => panic!("unreachable"),
        }

        bytes
    }

    /// Gets the number of bytes the call takes
    pub fn size(&self) -> usize {
        2 + self.args.size()
    }

    /// Runs the instruction on the CPU
    pub fn run(self, cpu: &mut Cpu) {
        self.instruction.get_func()(cpu, self.args)
    }
}
impl Display for InstructionCall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.args.num() {
            0 => write!(f, "{}()", self.instruction),
            1 => write!(f, "{}({})", self.instruction, self.args.0.clone().unwrap()),
            2 => write!(f, "{}({}, {})", self.instruction, self.args.0.clone().unwrap(), self.args.1.clone().unwrap()),
            _ => panic!("unreachable"),
        }
    }
}