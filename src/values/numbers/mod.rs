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