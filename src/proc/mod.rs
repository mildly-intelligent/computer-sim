/// Assembles code into bytes
pub mod assembler;
/// Encapsulates instruction sets and other instruction related things
mod instructions;
/// Stores the cpu interrupts and their functions
mod interrupts;

use crate::internal_prelude::*;

pub use instructions::InstructionSet as IS;
pub use interrupts::Interrupt;
use std::fmt::Display;

/// Similar to [Args] however, the key difference is that
/// this stores all numbers of arguments in one struct as opposed to an enum
#[derive(Debug, Clone, PartialEq)]
pub struct _Args(pub Arg, pub Arg);
impl _Args {
    /// Tries to create a new value. Returns [Err] if `arg1` is [Arg::None] but `arg2` isn't.
    /// ## Example
    /// ### ! Fails !
    /// ```should_panic
    /// use computer::{prelude::*, proc::_Args};
    /// _Args::try_new(Arg::None, Arg::Imm(0.into())).unwrap();
    /// ```
    pub fn try_new(arg1: Arg, arg2: Arg) -> Result<Self, AssemblerError> {
        if arg1.is_none() && arg2.is_some() {
            Err(AssemblerError::MissingFirstArgument)
        } else {
            Ok(Self(arg1, arg2))
        }
    }

    /// Gets the number of arguments in the group.
    /// ## Example
    /// ```
    /// use computer::{prelude::*, proc::_Args};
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
    /// use computer::{prelude::*, proc::_Args};
    /// let args = _Args::try_new(Arg::Imm(0.into()), Arg::Reg(0)).unwrap();
    /// assert_eq!(args.get_types(), 0b0011_0001);
    /// ```
    pub fn get_types(&self) -> u8 {
        let a: u8 = match &self.0 {
            Arg::None   => 0b0000,
            Arg::Reg(_) => 0b0001,
            Arg::Addr(_) => 0b0010,
            Arg::Lbl(_)  |
            Arg::Imm(_) => 0b0011,
            Arg::RegAddr(_) => 0b0100,
            Arg::RegI(_) => 0b0101,
            Arg::ImmI(_) => 0b0110,
            Arg::String(_) => 0b0111,
        };
        let b: u8 = match &self.1 {
            Arg::None   => 0b0000,
            Arg::Reg(_) => 0b0001,
            Arg::Addr(_) => 0b0010,
            Arg::Lbl(_)  |
            Arg::Imm(_) => 0b0011,
            Arg::RegAddr(_) => 0b0100,
            Arg::RegI(_) => 0b0101,
            Arg::ImmI(_) => 0b0110,
            Arg::String(_) => 0b0111,
        };

        (a << 4) + b
    }

    /// Gets the size in bytes of the value
    /// # Example
    /// ```
    /// use computer::{prelude::*, proc::_Args};
    /// let args = _Args::try_new(Arg::Imm(0.into()), Arg::Reg(0)).unwrap();
    /// assert_eq!(args.get_size(), 3);
    /// ```
    pub fn get_size(&self) -> usize {
        (match self.get_types() & 0b11110000 {
            0b0000_0000 => 0,
            0b0100_0000  |
            0b0001_0000 => 1,
            0b0010_0000  |
            0b0101_0000  |
            0b0110_0000  |
            0b0011_0000 => 2,
            _ => unreachable!(),
        }) + 
        match self.get_types() & 0b00001111 {
            0b0000_0000 => 0,
            0b0000_0100  |
            0b0000_0001 => 1,
            0b0000_0010  |
            0b0000_0101  |
            0b0000_0110  |
            0b0000_0011 => 2,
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
        match self.clone().into() {
            Args::Args0(args0) => Ok(args0),
            _ => Err(RuntimeError::WrongNumberArgs { expect: 0, got: self.num() })
        }
    }
}
impl TryInto<Args1> for _Args {
    type Error = RuntimeError;
    fn try_into(self) -> Result<Args1, Self::Error> {
        match self.clone().into() {
            Args::Args1(args1) => Ok(args1),
            _ => Err(RuntimeError::WrongNumberArgs { expect: 1, got: self.num() })
        }
    }
}
impl TryInto<Args2> for _Args {
    type Error = RuntimeError;
    fn try_into(self) -> Result<Args2, Self::Error> {
        match self.clone().into() {
            Args::Args2(args2) => Ok(args2),
            _ => Err(RuntimeError::WrongNumberArgs { expect: 2, got: self.num() }),
        }
    }
}

/// A struct containing a function call
#[derive(Debug, PartialEq)]
pub struct InstructionCall {
    /// The instruction to call
    pub instruction: IS,
    /// The operands to call it with
    pub args: _Args,
}
impl InstructionCall {
    /// Tries to create a new call, will return [Err] under the same conditions as [Args::try_new]
    pub fn try_new(instruction: IS, arg1: Arg, arg2: Arg) -> Result<Self, AssemblerError> {
        Ok(Self {
            instruction,
            args: _Args::try_new(arg1, arg2)?,
        })
    }

    /// Gets the byte string for the full call
    /// # Example
    /// ```
    /// use computer::prelude::*;
    /// let call = InstructionCall::try_new(
    ///     IS::MOV,
    ///     Arg::Addr(0x5000.into()),
    ///     Arg::RegAddr(3),
    /// ).unwrap();
    /// assert_eq!(call.as_bytes(), vec![0x01, 0b0010_0100, 0x00, 0x50, 0x03]);
    /// ```
    pub fn as_bytes(&self) -> Vec<u8> {
        let (arg1, arg2) = self.args.clone().into();
        let mut bytes = vec![self.instruction.clone().get_opcode(), self.args.get_types()];
        match self.args.num() {
            0 => (),
            1 => {
                match self.args.0.get_size() {
                    1 => bytes.push(arg1.unwrap().low()),
                    2 => {
                        bytes.push(arg1.unwrap().low());
                        bytes.push(arg1.unwrap().high());
                    },
                    _ => unreachable!()
                }
            },
            2 => {
                match self.args.0.get_size() {
                    1 => bytes.push(arg1.unwrap().low()),
                    2 => {
                        bytes.push(arg1.unwrap().low());
                        bytes.push(arg1.unwrap().high());
                    },
                    _ => unreachable!()
                }
                match self.args.1.get_size() {
                    1 => bytes.push(arg2.unwrap().low()),
                    2 => {
                        bytes.push(arg2.unwrap().low());
                        bytes.push(arg2.unwrap().high());
                    },
                    _ => unreachable!()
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
}
impl Display for InstructionCall {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let call = match self.args.num() {
            0 => format!("{}()", self.instruction),
            1 => format!("{}({})", self.instruction, self.args.0),
            2 => format!("{}({}, {})", self.instruction, self.args.0, self.args.1),
            _ => unreachable!(),
        };
        
        write!(f, "{call:20}")
    }
}