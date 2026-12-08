use std::fmt::{Display, UpperHex};

use crate::values::WordTrait as WordTrait;

fn as_twos_comp(v: i16) -> u16 {
    let sign = v.signum() == -1;
    let mag = v.unsigned_abs();
    if sign { twos_comp(mag) }
    else { mag }
}
fn from_twos_comp(v: u16) -> i16 {
    let sign = v & 0x8000 != 0;
    let mag = (if sign { twos_comp(v) } else { v } & 0x7FFF) as i16;
    if v == 0x8000 { i16::MIN }
    else if sign { -mag }
    else { mag }
}
fn twos_comp(v: u16) -> u16 {
    (!v).wrapping_add(1)
}

/// 16-bit Value
#[derive(Debug, Clone, Copy, PartialEq, Eq, Ord)]
pub struct Word(u8, u8);
impl Word {
    /// Create a new [Word] from its raw, two's complement high and low bytes.
    /// To get a [Word] from a [i16], use [Word::from] instead
    pub fn new(low: u8, high: u8) -> Self {
        Self (low, high)
    }

    pub fn from_raw(word: super::unsigned_word::Word) -> Self {
        Self::new(word.low(), word.high())
    }

    /// Gets the sign
    pub fn sign(self) -> bool { (self.1 & 0x80) != 0 }

    /// Gets the raw underlying byte value
    pub fn raw(self) -> u16 { ((self.high() as u16) << 8) + self.low() as u16 }
}
impl From<i16> for Word {
    fn from(value: i16) -> Self {
        let value = as_twos_comp(value);
        Self::new((value&0x00FF) as u8, ((value&0xFF00)>>8) as u8)
    }
}
impl From<u16> for Word {
    fn from(value: u16) -> Self {
        Self::from(from_twos_comp(value))
    }
}
impl From<Word> for i16 {
    fn from(value: Word) -> Self {
        from_twos_comp(value.raw())
    }
}

impl PartialOrd for Word {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        i16::from(*self).partial_cmp(&i16::from(*other))
    }
}
impl PartialOrd<i16> for Word {
    fn partial_cmp(&self, other: &i16) -> Option<std::cmp::Ordering> {
        i16::from(*self).partial_cmp(other)
    }
}
impl PartialEq<i16> for Word {
    fn eq(&self, other: &i16) -> bool {
        i16::from(*self) == *other
    }
}

impl std::ops::Add for Word {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output { (i16::from(self) + i16::from(rhs)).into() }
}
impl std::ops::Add<i16> for Word {
    type Output = Self;
    fn add(self, rhs: i16) -> Self::Output { (self + Word::from(rhs)).into() }
}

impl std::ops::Sub for Word {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output { (i16::from(self) - i16::from(rhs)).into() }
}
impl std::ops::Sub<i16> for Word {
    type Output = Self;
    fn sub(self, rhs: i16) -> Self::Output { (self - Word::from(rhs)).into() }
}

impl std::ops::Mul for Word {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output { (i16::from(self) * i16::from(rhs)).into() }
}
impl std::ops::Mul<i16> for Word {
    type Output = Self;
    fn mul(self, rhs: i16) -> Self::Output { (self * Word::from(rhs)).into() }
}

impl std::ops::Div for Word {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output { (i16::from(self) / i16::from(rhs)).into() }
}
impl std::ops::Div<i16> for Word {
    type Output = Self;
    fn div(self, rhs: i16) -> Self::Output { (self / Word::from(rhs)).into() }
}

impl std::ops::Rem for Word {
    type Output = Self;
    fn rem(self, rhs: Self) -> Self::Output { (i16::from(self) % i16::from(rhs)).into() }
}
impl std::ops::Rem<i16> for Word {
    type Output = Self;
    fn rem(self, rhs: i16) -> Self::Output { (self % Word::from(rhs)).into() }
}

impl std::ops::Neg for Word {
    type Output = Self;
    fn neg(self) -> Self::Output {
        (-i16::from(self)).into()
    }
}

impl std::ops::BitOr for Word {
    type Output = Word;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self::from(i16::from(self) | i16::from(rhs))
    }
}
impl std::ops::BitOr<i16> for Word {
    type Output = Word;

    fn bitor(self, rhs: i16) -> Self::Output {
        Self::from(i16::from(self) | rhs)
    }
}

impl std::ops::BitAnd for Word {
    type Output = Word;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self::from(i16::from(self) & i16::from(rhs))
    }
}
impl std::ops::BitAnd<i16> for Word {
    type Output = Word;
    fn bitand(self, rhs: i16) -> Self::Output {
        Self::from(i16::from(self) & rhs)
    }
}

impl Display for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let magnitude = i16::from(*self).unsigned_abs();
        let sign = self.sign();
        write!(f, "{}{magnitude}", if sign { '-' } else { '+' })
    }
}
impl UpperHex for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let magnitude = i16::from(*self).unsigned_abs();
        let sign = self.sign();
        write!(f, "{}{magnitude:04X}", if sign { '-' } else { '+' })
    }
}

impl super::WordTrait for Word {
    /// Get the low byte
    fn low(self) -> u8 { self.0 }
    /// Get the high byte
    fn high(self) -> u8 { self.1 }
}