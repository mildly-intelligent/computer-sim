use std::ops;

pub mod signed_word;
pub mod unsigned_word;

pub trait Word
  : Sized
  + ops::Add + ops::Add<Self::Inner>
  + ops::Sub + ops::Sub<Self::Inner>
  + ops::Mul + ops::Mul<Self::Inner>
  + ops::Div + ops::Div<Self::Inner>
  + ops::Rem + ops::Rem<Self::Inner>
  + From<Self::Inner>
  + std::fmt::Debug
  + Clone + Copy
  + PartialEq + PartialEq<Self::Inner> + Eq
  + PartialOrd + PartialOrd<Self::Inner> + Ord
{
    type Inner: num::Integer + From<Self>;
}

pub use unsigned_word::Word as WordU;
pub use signed_word::Word as WordI;

#[cfg(test)]
mod test;