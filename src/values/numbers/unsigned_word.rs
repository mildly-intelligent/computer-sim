use std::fmt::{Binary, Display, UpperHex};

use crate::values::WordTrait;

/// 16-bit unsigned value
#[derive(Debug, Clone, Copy, PartialEq, Eq, Ord)]
pub struct Word(u8, u8);
impl Word {
    /// Create a new [Word] from its high and low bytes.
    /// To get a [Word] from a [u16], use [Word::from] instead
    pub fn new(low: u8, high: u8) -> Self {
        Self (low, high)
    }
}
impl From<u16> for Word {
    fn from(value: u16) -> Self {
        Self (
            (value & 0x00FF) as u8,
            ((value & 0xFF00) >> 8) as u8,
        )
    }
}

impl PartialOrd for Word {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        u16::from(*self).partial_cmp(&u16::from(*other))
    }
}
impl PartialOrd<u16> for Word {
    fn partial_cmp(&self, other: &u16) -> Option<std::cmp::Ordering> {
        u16::from(*self).partial_cmp(other)
    }
}

impl std::ops::Add for Word {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output { (u16::from(self) + u16::from(rhs)).into() }
}
impl std::ops::Add<u16> for Word {
    type Output = Self;
    fn add(self, rhs: u16) -> Self::Output { (self + Word::from(rhs)).into() }
}

impl std::ops::Sub for Word {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output { (u16::from(self) - u16::from(rhs)).into() }
}
impl std::ops::Sub<u16> for Word {
    type Output = Self;
    fn sub(self, rhs: u16) -> Self::Output { (self - Word::from(rhs)).into() }
}

impl std::ops::Mul for Word {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output { (u16::from(self) * u16::from(rhs)).into() }
}
impl std::ops::Mul<u16> for Word {
    type Output = Self;
    fn mul(self, rhs: u16) -> Self::Output { (self * Word::from(rhs)).into() }
}

impl std::ops::Div for Word {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output { (u16::from(self) / u16::from(rhs)).into() }
}
impl std::ops::Div<u16> for Word {
    type Output = Self;
    fn div(self, rhs: u16) -> Self::Output { (self / Word::from(rhs)).into() }
}

impl std::ops::Rem for Word {
    type Output = Self;
    fn rem(self, rhs: Self) -> Self::Output { (u16::from(self) % u16::from(rhs)).into() }
}
impl std::ops::Rem<u16> for Word {
    type Output = Self;
    fn rem(self, rhs: u16) -> Self::Output { (self % Word::from(rhs)).into() }
}

impl std::ops::BitOr for Word {
    type Output = Word;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self::from(u16::from(self) | u16::from(rhs))
    }
}
impl std::ops::BitOr<u16> for Word {
    type Output = Word;

    fn bitor(self, rhs: u16) -> Self::Output {
        Self::from(u16::from(self) | rhs)
    }
}

impl std::ops::BitAnd for Word {
    type Output = Word;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self::from(u16::from(self) & u16::from(rhs))
    }
}
impl std::ops::BitAnd<u16> for Word {
    type Output = Word;

    fn bitand(self, rhs: u16) -> Self::Output {
        Self::from(u16::from(self) & rhs)
    }
}

impl std::ops::Not for Word {
    type Output = Word;

    fn not(self) -> Self::Output {
        (!u16::from(self)).into()
    }
}

impl PartialEq<u16> for Word {
    fn eq(&self, other: &u16) -> bool {
        u16::from(*self) == *other
    }
}

impl From<Word> for u16 {
    fn from(value: Word) -> u16 {
        ((value.1 as u16) << 8) + value.0 as u16
    }
}
impl Display for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&u16::from(*self), f)
    }
}
impl UpperHex for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        UpperHex::fmt(&u16::from(*self), f)
    }
}
impl Binary for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if f.alternate() {
            write!(f, "0b{:08b}_{:08b}", self.high(), self.low())
        } else {
            Binary::fmt(&u16::from(*self), f)
        }
    }
}

impl super::WordTrait for Word {
    fn low(self) -> u8 { self.0 }
    fn high(self) -> u8 { self.1 }
}

impl super::WordTrait for u8 {
    fn low(self) -> u8 { self }
    fn high(self) -> u8 { panic!("Byte has no high byte") }
}