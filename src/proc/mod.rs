/// Assembles code into bytes
pub mod assembler;

use crate::internal_prelude::*;
use crate::cpu::Cpu;

use std::fmt::Display;

/// Similar to [Args] however, the key difference is that
/// this stores all numbers of arguments in one struct as opposed to an enum
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct _Args(pub Arg, pub Arg);
impl _Args {
    /// Tries to create a new value. Returns [Err] if `arg1` is [Arg::None] but `arg2` isn't.
    /// ## Example
    /// ### ! Fails !
    /// ```should_panic
    /// use computer::{proc::_Args, values::Arg};
    /// _Args::try_new(Arg::None, Arg::Imm(0.into())).unwrap();
    /// ```
    pub fn try_new(arg1: Arg, arg2: Arg) -> Result<Self, ()> {
        if arg1.is_none() && arg2.is_some() {
            Err(())
        } else {
            Ok(Self(arg1, arg2))
        }
    }

    /// Gets the number of arguments in the group.
    /// ## Example
    /// ```
    /// use computer::{proc::_Args, values::Arg};
    /// let args = _Args::try_new(Arg::Imm(0.into()), Arg::None).unwrap();
    /// assert_eq!(args.num(), 1);
    /// ```
    pub fn num(&self) -> usize {
        [&self.0, &self.1].iter()
            .cloned()
            .filter(|a| **a != Arg::None)
            .count()
    }

    /// Gets the types of the two arguments as a 4-bit chunk
    /// ## Example
    /// ```
    /// use computer::{proc::_Args, values::Arg};
    /// let args = _Args::try_new(Arg::Imm(0.into()), Arg::Reg(0)).unwrap();
    /// assert_eq!(args.get_types(), 0b1101);
    /// ```
    pub fn get_types(&self) -> u8 {
        let a: u8 = match &self.0 {
            Arg::None   => 0b00,
            Arg::Reg(_) => 0b01,
            Arg::Adr(_) => 0b10,
            Arg::Lbl(_)  |
            Arg::Imm(_) => 0b11,
        };
        let b: u8 = match &self.1 {
            Arg::None   => 0b00,
            Arg::Reg(_) => 0b01,
            Arg::Adr(_) => 0b10,
            Arg::Lbl(_)  |
            Arg::Imm(_) => 0b11,
        };

        (a << 2) + b
    }

    /// Gets the size in bytes of the value
    /// # Example
    /// ```
    /// use computer::{proc::_Args, values::Arg};
    /// let args = _Args::try_new(Arg::Imm(0.into()), Arg::Reg(0)).unwrap();
    /// assert_eq!(args.get_size(), 3);
    /// ```
    pub fn get_size(&self) -> usize {
        (match self.get_types() & 0b1100 {
            0b0000 => 0,
            0b0100 => 1,
            0b1000  |
            0b1100 => 2,
            _ => unreachable!(),
        }) + 
        match self.get_types() & 0b0011 {
            0b0000 => 0,
            0b0001 => 1,
            0b0010  |
            0b0011 => 2,
            _ => unreachable!(),
        }
    }
}
impl Into<(Option<Word>, Option<Word>)> for _Args {
    fn into(self) -> (Option<Word>, Option<Word>) {
        (
            Value::try_from(self.0).ok().and_then(|a| Some(a.into())),
            Value::try_from(self.1).ok().and_then(|a| Some(a.into())),
        )
    }
}
impl TryInto<Args0> for _Args {
    type Error = RuntimeError;
    fn try_into(self) -> Result<Args0, Self::Error> {
        match self.into() {
            Args::Args0(args0) => Ok(args0),
            Args::Args1(_) => todo!(),
            Args::Args2(_) => todo!(),
        }
    }
}
impl TryInto<Args1> for _Args {
    type Error = RuntimeError;
    fn try_into(self) -> Result<Args1, Self::Error> {
        match self.into() {
            Args::Args0(_) => todo!(),
            Args::Args1(args1) => Ok(args1),
            Args::Args2(_) => todo!(),
        }
    }
}
impl TryInto<Args2> for _Args {
    type Error = RuntimeError;
    fn try_into(self) -> Result<Args2, Self::Error> {
        match self.into() {
            Args::Args1(_) => todo!(),
            Args::Args0(_) => todo!(),
            Args::Args2(args2) => Ok(args2),
        }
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
    /// Gets the opcode of the instruction
    pub fn get_opcode(self) -> u8 {
        self as isize as u8
    }

    /// Gets the number of arguments an instruction takes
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
    pub args: _Args,
}
impl InstructionCall {
    /// Tries to create a new call, will return [Err] under the same conditions as [Args::try_new]
    pub fn try_new(instruction: Instruction, arg1: Arg, arg2: Arg) -> Result<Self, ()> {
        Ok(Self {
            instruction,
            args: _Args::try_new(arg1, arg2)?,
        })
    }

    /// Gets the byte string for the full call
    /// # Example
    /// ```
    /// use computer::{proc::{InstructionCall as IC, Instruction, _Args}, values::Arg};
    /// let call = IC::try_new(
    ///     Instruction::PUSH,
    ///     Arg::Imm(5.into()),
    ///     Arg::None,
    /// ).unwrap();
    /// assert_eq!(call.as_bytes(), vec![0x10, 0b1100, 0x05, 0x00]);
    /// ```
    pub fn as_bytes(&self) -> Vec<u8> {
        let (arg1, arg2) = self.args.into();
        let mut bytes = vec![self.instruction.clone().get_opcode(), self.args.get_types()];
        match self.args.num() {
            0 => (),
            1 => {
                if let Arg::Reg(reg) = self.args.0 {
                    bytes.push(reg);
                } else {
                    bytes.push(arg1.unwrap().low());
                    bytes.push(arg1.unwrap().high());
                }
            },
            2 => {
                if let Arg::Reg(reg) = self.args.0 {
                    bytes.push(reg);
                } else {
                    bytes.push(arg1.unwrap().low());
                    bytes.push(arg1.unwrap().high());
                }
                if let Arg::Reg(reg) = self.args.1 {
                    bytes.push(reg);
                } else {
                    bytes.push(arg2.unwrap().low());
                    bytes.push(arg2.unwrap().high());
                }
            },
            _ => unreachable!(),
        }

        bytes
    }

    /// Gets the number of bytes the call takes
    pub fn get_size(&self) -> usize {
        2 + self.args.get_size()
    }

    /// Runs the instruction on the CPU
    pub fn run(self, cpu: &mut Cpu) -> Result<(), RuntimeError> {
        match self.instruction {
            Instruction::ADC =>  Cpu::ADC(cpu, self.args.try_into()?),
            Instruction::ADD =>  Cpu::ADD(cpu, self.args.try_into()?),
            Instruction::AND =>  Cpu::AND(cpu, self.args.try_into()?),
            Instruction::DEC =>  Cpu::DEC(cpu, self.args.try_into()?),
            Instruction::DIV =>  Cpu::DIV(cpu, self.args.try_into()?),
            Instruction::HLT =>  Cpu::HLT(cpu, self.args.try_into()?),
            Instruction::INC =>  Cpu::INC(cpu, self.args.try_into()?),
            Instruction::JMP =>  Cpu::JMP(cpu, self.args.try_into()?),
            Instruction::MOV =>  Cpu::MOV(cpu, self.args.try_into()?),
            Instruction::MUL =>  Cpu::MUL(cpu, self.args.try_into()?),
            Instruction::NOP =>  Cpu::NOP(cpu, self.args.try_into()?),
            Instruction::NOT =>  Cpu::NOT(cpu, self.args.try_into()?),
            Instruction::OR =>   Cpu::OR(cpu, self.args.try_into()?),
            Instruction::POP =>  Cpu::POP(cpu, self.args.try_into()?),
            Instruction::PUSH => Cpu::PUSH(cpu, self.args.try_into()?),
            Instruction::RCR =>  Cpu::RCR(cpu, self.args.try_into()?),
            Instruction::RCL =>  Cpu::RCL(cpu, self.args.try_into()?),
            Instruction::ROR =>  Cpu::ROR(cpu, self.args.try_into()?),
            Instruction::ROL =>  Cpu::ROL(cpu, self.args.try_into()?),
            Instruction::SUB =>  Cpu::SUB(cpu, self.args.try_into()?),
            Instruction::XOR =>  Cpu::XOR(cpu, self.args.try_into()?),
        };
        Ok(())
    }
}
impl Display for InstructionCall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.args.num() {
            0 => write!(f, "{}()", self.instruction),
            1 => write!(f, "{}({})", self.instruction, self.args.0),
            2 => write!(f, "{}({}, {})", self.instruction, self.args.0, self.args.1),
            _ => unreachable!(),
        }
    }
}