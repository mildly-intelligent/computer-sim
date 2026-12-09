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
impl std::fmt::Display for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", match self {
            Word::Byte(byte)  => *byte as i32,
            Word::WordU(word) => u16::from(*word) as i32,
            Word::WordI(word) => i16::from(*word) as i32,
        })
    }
}
impl std::fmt::UpperHex for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:04X}", match self {
            Word::Byte(byte)  => *byte as i32,
            Word::WordU(word) => u16::from(*word) as i32,
            Word::WordI(word) => i16::from(*word) as i32,
        })
    }
}

#[cfg(test)]
mod test;