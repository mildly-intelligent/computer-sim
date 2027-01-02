use std::fmt::Display;

mod numbers;
pub use numbers::*;

use crate::proc::assembler::Token;

/// Enumeration of allowable values
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Value {
    /// Register
    Reg(u8),
    /// Signed register
    RegI(u8),
    /// Memory address
    Addr(WordU),
    /// Value of register is used as a memory address
    RegAddr(u8),
    /// Immediate unsigned value
    Imm(WordU),
    /// Immediate signed value
    ImmI(WordI),
    /// A string
    String(String),
}
impl Value {
    pub fn get_type(&self) -> u8 {
        Arg::from(Some(self.clone())).get_type()
    }

    pub fn get_size(&self) -> usize {
        Arg::from(Some(self.clone())).get_size()
    }
}
impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", Into::<Arg>::into(self.to_owned()))
    }
}
impl Into<WordU> for Value {
    fn into(self) -> WordU {
        match self {
            Self::Reg(index) => (index as u16).into(),
            Self::RegI(index) => (index as u16).into(),
            Self::Addr(word) => word,
            Self::RegAddr(index) => (index as u16).into(),
            Self::Imm(word) => word,
            _ => todo!(),
        }
    }
}
impl Into<WordI> for Value {
    fn into(self) -> WordI {
        match self {
            Self::ImmI(word) => word,
            _ => todo!(),
        }
    }
}
impl Into<Word> for Value {
    fn into(self) -> Word {
        match self {
            Value::Reg(byte)      |
            Value::RegI(byte)     |
            Value::RegAddr(byte) => Word::Byte(byte),
            Value::Addr(word)   |
            Value::Imm(word)   => Word::WordU(word),
            Value::ImmI(word)  => Word::WordI(word),
            _ => todo!(),
        }
    }
}
impl Into<Arg> for Value {
    fn into(self) -> Arg {
        match self {
            Self::Reg(val) => Arg::Reg(val),
            Self::RegI(val) => Arg::RegI(val),
            Self::Addr(word) => Arg::Addr(word),
            Self::RegAddr(val) => Arg::RegAddr(val),
            Self::Imm(word) => Arg::Imm(word),
            Self::ImmI(word) => Arg::ImmI(word),
            Self::String(string) => Arg::String(string),
        }
    }
}
impl TryFrom<Arg> for Value {
    type Error = ();

    fn try_from(value: Arg) -> Result<Value, Self::Error> {
        Ok(match value {
            Arg::Reg(val) => Value::Reg(val),
            Arg::RegI(val) => Value::RegI(val),
            Arg::Addr(word) => Value::Addr(word),
            Arg::RegAddr(val) => Value::RegAddr(val),
            Arg::Imm(word) => Value::Imm(word),
            Arg::ImmI(word) => Value::ImmI(word),
            Arg::String(string) => Value::String(string),
            _ => Err(())?
        })
    }
}

/// Enumeration of types that can be used in an instruction operand
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Arg {
    /// Empty argument
    None,
    /// Register
    Reg(u8),
    /// Signed register
    RegI(u8),
    /// Memory address
    Addr(WordU),
    /// Value of register is used as a memory address
    RegAddr(u8),
    /// Immediate unsigned value
    Imm(WordU),
    /// Immediate signed value
    ImmI(WordI),
    /// Label
    Lbl(u64),
    /// String
    String(String),
}
impl Arg {
    /// Returns `true` if the arg is [Arg::None].
    pub fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    /// Returns `true` if the arg is not [Arg::None].
    pub fn is_some(&self) -> bool {
        !self.is_none()
    }

    /// Returns the 4-bit value corresponding to the argument's type
    pub fn get_type(&self) -> u8 {
        match self {
            Arg::None       => 0b0000,
            Arg::Reg(_)     => 0b0001,
            Arg::Addr(_)    => 0b0010,
            Arg::Lbl(_)      |
            Arg::Imm(_)     => 0b0011,
            Arg::RegAddr(_) => 0b0100,
            Arg::RegI(_)    => 0b0101,
            Arg::ImmI(_)    => 0b0110,
            Arg::String(_)  => 0b0111,
        }
    }

    /// Returns the number of bytes
    pub fn get_size(&self) -> usize {
        match self {
            Arg::None       => 0,
            Arg::RegI(_)     |
            Arg::RegAddr(_)  |
            Arg::Reg(_)     => 1,
            Arg::Addr(_)     |
            Arg::Lbl(_)      |
            Arg::Imm(_)      |
            Arg::ImmI(_)    => 2,
            Arg::String(s) => {
                s.len() + 1 // Add one to account for trailing \0
            }
        }
    }

    /// Gets the bytes of the argument
    pub fn as_bytes(&self) -> Vec<u8> {
        if let Self::String(s) = self {
            let mut bytes: Vec<_> = s.bytes().collect();
            bytes.push(b'\0');
            bytes
        } else {
            let word: Option<Word> = self.clone().into();
            match self.get_size() {
                0 => vec![],
                1 => vec![word.unwrap().low()],
                2 => vec![word.unwrap().low(), word.unwrap().high()],
                _ => unreachable!()
            }
        }
    }

    /// Returns true if the value is signed ([Self::RegI] will be false because it stores an unsigned index)
    pub fn is_signed(&self) -> bool {
        match self {
            Self::ImmI(_) => true,
            _ => false,
        }
    }
}
impl Into<Option<Word>> for Arg {
    fn into(self) -> Option<Word> {
        // i just realized this is probably not a good way to do this
        Value::try_from(self).ok().and_then(|a| Some(a.into()))
    }
}
impl From<Option<Value>> for Arg {
    fn from(value: Option<Value>) -> Self {
        match value {
            None => Arg::None,
            Some(value) => match value {
                Value::Reg(v) => Arg::Reg(v),
                Value::RegI(v) => Arg::RegI(v),
                Value::Addr(word) => Arg::Addr(word),
                Value::RegAddr(v) => Arg::RegAddr(v),
                Value::Imm(word) => Arg::Imm(word),
                Value::ImmI(word) => Arg::ImmI(word),
                Value::String(string) => Arg::String(string),
            },
        }
    }
}
impl TryFrom<Token> for Arg {
    type Error = ();

    fn try_from(value: Token) -> Result<Self, Self::Error> {
        Ok(match value {
            Token::Register(v) => Arg::Reg(v),
            Token::SignedRegister(v) => Arg::RegI(v),
            Token::Address(v) => Arg::Addr(v),
            Token::RegisterAddress(v) => Arg::RegAddr(v),
            Token::Immediate(v) => Arg::Imm(v),
            Token::SignedImmediate(v) => Arg::ImmI(v),
            Token::Str(v) => Arg::String(v),
            Token::Label(v) => Arg::Lbl(v),
            _ => Err(())?
        })
    }
}
impl Display for Arg {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Reg(val) => match val {
                0 => write!(f, "%ax"),
                1 => write!(f, "%bx"),
                2 => write!(f, "%cx"),
                3 => write!(f, "%dx"),
                4 => write!(f, "%sp"),
                5 => write!(f, "%ip"),
                6 => write!(f, "%flags"),
                _ => panic!("Invalid register")
            },
            Self::RegI(val) => write!(f, "+{}", Self::Reg(*val)),
            Self::Addr(val) => write!(f, "$0x{val:02X}"),
            Self::RegAddr(val) => write!(f, "${}", Self::Reg(*val)),
            Self::Imm(val) => write!(f, "{val}"),
            Self::ImmI(val) => write!(f, "{val}"),
            Self::Lbl(val) => write!(f, "_{val}"),
            Self::String(val) => write!(f, "{val}"),
            Self::None => write!(f, "NUL"),
        }
    }
}

/// Arguments for a zero argument instruction
#[derive(Debug, Clone, PartialEq)]
pub struct Args0;

/// Arguments for a one argument instruction
#[derive(Debug, Clone, PartialEq)]
pub struct Args1(pub Value);

/// Arguments for a two argument instruction
#[derive(Debug, Clone, PartialEq)]
pub struct Args2(pub Value, pub Value);

/// Enumeration of argument sets
#[derive(Debug, Clone, PartialEq)]
pub enum Args {
    /// See [Args0]
    Args0(Args0),
    /// See [Args1]
    Args1(Args1),
    /// See [Args2]
    Args2(Args2),
}
impl Args {
    pub fn try_new(arg1: Arg, arg2: Arg) -> Result<Self, ()> {
        let condition = (arg1.is_some() as u8) << 1 + (arg2.is_some() as u8);
        Ok(match condition {
            0b00 => Self::Args0(Args0),
            0b01 => Self::Args1(Args1(arg1.try_into().unwrap())),
            0b10 => Err(())?,
            0b11 => Self::Args2(Args2(arg1.try_into().unwrap(), arg2.try_into().unwrap())),
            _ => unreachable!(),
        })
    }

    pub fn num(&self) -> usize {
        match self {
            Self::Args0(_) => 0,
            Self::Args1(_) => 1,
            Self::Args2(_) => 2,
        }
    }

    pub fn get_types(&self) -> u8 {
        let (a, b) = match self {
            Self::Args0(Args0)                                 => (0b00,              0b00),
            Self::Args1(Args1(value1))                 => (value1.get_type(), 0b00),
            Self::Args2(Args2(value1, value2)) => (value1.get_type(), value2.get_type()),
        };

        (a << 2) + b
    }

    pub fn get_size(&self) -> usize {
        let (a, b) = match self {
            Self::Args0(Args0)                                 => (0b00,              0b00),
            Self::Args1(Args1(value1))                 => (value1.get_size(), 0b00),
            Self::Args2(Args2(value1, value2)) => (value1.get_size(), value2.get_size()),
        };

        a + b
    }

    pub fn first(&self) -> Option<Value> {
        match self {
            Self::Args0(Args0)               => None,
            Self::Args1(Args1(v))     |
            Self::Args2(Args2(v, _)) => Some(v.to_owned()),
        }
    }
    pub fn second(&self) -> Option<Value> {
        match self {
            Self::Args0(Args0)                |
            Self::Args1(Args1(_))            => None,
            Self::Args2(Args2(_, v)) => Some(v.to_owned()),
        }
    }
}
impl From<crate::proc::_Args> for Args {
    fn from(value: crate::proc::_Args) -> Self {
        match value.num() {
            0 => Self::Args0(Args0),
            1 => Self::Args1(Args1(value.0.try_into().unwrap())),
            2 => Self::Args2(Args2(value.0.try_into().unwrap(), value.1.try_into().unwrap())),
            _ => unreachable!(),
        }
    }
}
impl<A, B> Into<(Option<A>, Option<B>)> for Args
where A: WordTrait + From<Value>, B: WordTrait + From<Value> {
    fn into(self) -> (Option<A>, Option<B>) {
        (
            self.first().and_then(|a| Some(a.into())),
            self.second().and_then(|a| Some(a.into())),
        )
    }
}