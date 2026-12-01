use std::fmt::{Display, UpperHex};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Word(u8, u8);
impl Word {
    pub fn new(low: u8, high: u8) -> Self {
        Self (low, high)
    }

    pub fn raw(&self) -> Vec<u8> {
        vec![self.0, self.1]
    }

    pub fn low(self) -> u8 { self.0 }
    pub fn high(self) -> u8 { self.1 }
}
impl From<u16> for Word {
    fn from(value: u16) -> Self {
        Self (
            (value & 0x00FF) as u8,
            ((value & 0xFF00) >> 8) as u8,
        )
    }
}
impl From<Word> for u16 {
    fn from(value: Word) -> u16 {
        (value.1 as u16) << 8 + value.0 as u16
    }
}
impl Display for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", u16::from(*self))
    }
}
impl UpperHex for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04X}", u16::from(*self))
    }
}

pub enum Value {
    Reg(u8),
    Adr(Word),
    Imm(Word),
}
impl Display for Value {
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
            Self::Adr(val) => write!(f, "$0x{:02X}", val),
            Self::Imm(val) => write!(f, "{}", val),
        }
    }
}
impl Into<Word> for Value {
    fn into(self) -> Word {
        match self {
            Self::Reg(index) => (index as u16).into(),
            Self::Adr(word) => word,
            Self::Imm(word) => word,
        }
    }
}
impl Into<Arg> for Value {
    fn into(self) -> Arg {
        match self {
            Self::Reg(val) => Arg::Reg(val),
            Self::Adr(word) => Arg::Adr(word),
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
            Arg::Imm(word) => Value::Imm(word),
            _ => Err(())?
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    None,
    Reg(u8),
    Adr(Word),
    Imm(Word),
    Lbl(u8),
}

impl Arg {
    /// Returns `true` if the arg is [`None`].
    ///
    /// [`None`]: Arg::None
    #[must_use]
    pub fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }
}
impl From<Option<Value>> for Arg {
    fn from(value: Option<Value>) -> Self {
        match value {
            None => Arg::None,
            Some(value) => match value {
                Value::Reg(v) => Arg::Reg(v),
                Value::Adr(word) => Arg::Adr(word),
                Value::Imm(word) => Arg::Imm(word),
            },
        }
    }
}