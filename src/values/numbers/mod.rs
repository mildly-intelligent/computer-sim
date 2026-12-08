use std::ops;

pub mod signed_word;
pub mod unsigned_word;

pub trait WordTrait
  : Sized
  + std::fmt::Debug
  + Clone + Copy
{
    fn low(self) -> u8;
    fn high(self) -> u8;
}
trait WordRaw:
  Sized
  + PartialEq + PartialEq<Self::Inner> + Eq
  + PartialOrd + PartialOrd<Self::Inner> + Ord
  + ops::Add + ops::Add<Self::Inner>
  + ops::Sub + ops::Sub<Self::Inner>
  + ops::Mul + ops::Mul<Self::Inner>
  + ops::Div + ops::Div<Self::Inner>
  + ops::Rem + ops::Rem<Self::Inner>
  + From<Self::Inner>
{
    type Inner: num::Integer + From<Self>;
}

pub use unsigned_word::Word as WordU;
pub use signed_word::Word as WordI;

#[derive(Debug, Clone, Copy)]
pub enum Word {
    Byte(u8),
    WordU(WordU),
    WordI(WordI),
}
impl WordTrait for Word {
    fn low(self) -> u8 {
        match self {
            Word::Byte(byte) => byte,
            Word::WordU(word) => word.low(),
            Word::WordI(word) => word.low(),
        }
    }

    fn high(self) -> u8 {
        match self {
            Word::Byte(_) => panic!("Byte has no high byte"),
            Word::WordU(word) => word.high(),
            Word::WordI(word) => word.high(),
        }
    }
}

#[cfg(test)]
mod test;