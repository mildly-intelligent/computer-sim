use std::fmt::Display;

mod numbers;
pub use numbers::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value {
    Reg(u8),
    Adr(WordU),
    RegAdr(u8),
    Imm(WordU),
}
impl Value {
    pub fn get_type(&self) -> u8 {
        match self {
            Self::Reg(_) => 0b0001,
            Self::Adr(_) => 0b0010,
            Self::Imm(_) => 0b0011,
            Self::RegAdr(_) => 0b0100,
        }
    }

    pub fn get_size(&self) -> usize {
        match self {
            Self::RegAdr(_) |
            Self::Reg(_) => 1,
            Self::Adr(_)  |
            Self::Imm(_) => 2,
        }
    }
}
impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", Into::<Arg>::into(*self))
    }
}
impl Into<WordU> for Value {
    fn into(self) -> WordU {
        match self {
            Self::Reg(index) => (index as u16).into(),
            Self::Adr(word) => word,
            Self::RegAdr(index) => (index as u16).into(),
            Self::Imm(word) => word,
        }
    }
}
impl Into<Arg> for Value {
    fn into(self) -> Arg {
        match self {
            Self::Reg(val) => Arg::Reg(val),
            Self::Adr(word) => Arg::Adr(word),
            Self::RegAdr(val) => Arg::RegAdr(val),
            Self::Imm(word) => Arg::Imm(word),
        }
    }
}
impl TryFrom<Arg> for Value {
    type Error = ();

    fn try_from(value: Arg) -> Result<Value, Self::Error> {
        Ok(match value {
            Arg::Reg(val) => Value::Reg(val),
            Arg::Adr(word) => Value::Adr(word),
            Arg::RegAdr(val) => Value::RegAdr(val),
            Arg::Imm(word) => Value::Imm(word),
            _ => Err(())?
        })
    }
}
pub enum ValueType {
    Reg,
    Adr,
    Imm,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Arg {
    None,
    Reg(u8),
    Adr(WordU),
    RegAdr(u8),
    Imm(WordU),
    Lbl(u8),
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

    /// Returns the number of bytes
    pub fn get_size(&self) -> usize {
        Value::try_from(*self).and_then(|a| Ok(a.get_size())).unwrap_or(0)
    }
}
impl From<Option<Value>> for Arg {
    fn from(value: Option<Value>) -> Self {
        match value {
            None => Arg::None,
            Some(value) => match value {
                Value::Reg(v) => Arg::Reg(v),
                Value::Adr(word) => Arg::Adr(word),
                Value::RegAdr(v) => Arg::RegAdr(v),
                Value::Imm(word) => Arg::Imm(word),
            },
        }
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
            Self::Adr(val) => write!(f, "$0x{val:02X}"),
            Self::RegAdr(val) => write!(f, "${}", Self::Reg(*val)),
            Self::Imm(val) => write!(f, "{val}"),
            Self::Lbl(val) => write!(f, "_{val}"),
            Self::None => write!(f, "NUL"),
        }
    }
}

pub trait ArgGroup {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Args0;
impl ArgGroup for Args0 {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Args1(pub Value);
impl ArgGroup for Args1 {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Args2(pub Value, pub Value);
impl ArgGroup for Args2 {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Args {
    Args0(Args0),
    Args1(Args1),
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
            Self::Args2(Args2(v, _)) => Some(*v),
        }
    }
    pub fn second(&self) -> Option<Value> {
        match self {
            Self::Args0(Args0)                |
            Self::Args1(Args1(_))            => None,
            Self::Args2(Args2(_, v)) => Some(*v),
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
impl Into<(Option<WordU>, Option<WordU>)> for Args {
    fn into(self) -> (Option<WordU>, Option<WordU>) {
        (
            self.first().and_then(|a| Some(a.into())),
            self.second().and_then(|a| Some(a.into())),
        )
    }
}