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

    /// Gets the types of the two arguments as two 4-bit chunks packed into a byte
    /// The most significant chunk is the first argument
    /// ## Example
    /// ```
    /// use computer::{prelude::*, proc::_Args};
    /// let args = _Args::try_new(Arg::Imm(0.into()), Arg::Reg(0)).unwrap();
    /// assert_eq!(args.get_types(), 0b0011_0001);
    /// ```
    pub fn get_types(&self) -> u8 {
        (self.0.get_type() << 4) + self.1.get_type()
    }

    /// Gets the size in bytes of the values
    /// # Example
    /// ```
    /// use computer::{prelude::*, proc::_Args};
    /// let args = _Args::try_new(Arg::Imm(0.into()), Arg::Reg(0)).unwrap();
    /// assert_eq!(args.get_size(), 3);
    /// ```
    pub fn get_size(&self) -> usize {
        self.0.get_size() + self.1.get_size()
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
        let mut bytes = vec![self.instruction.clone().get_opcode(), self.args.get_types()];
        bytes.append(&mut self.args.0.as_bytes());
        bytes.append(&mut self.args.1.as_bytes());
        println!();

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