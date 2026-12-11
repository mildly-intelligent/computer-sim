mod signed_word;
pub use signed_word::Word as WordI;

mod unsigned_word;
pub use unsigned_word::Word as WordU;

/// Trait for 16-bit values
pub trait WordTrait
  : Sized
  + std::fmt::Debug
  + Clone + Copy
{
    /// Gets the high byte
    fn low(self) -> u8;
    /// Gets the low byte
    fn high(self) -> u8;
}

/// Enumeration of numeric value types
#[derive(Debug, Clone, Copy)]
pub enum Word {
    /// 1-byte value
    Byte(u8),
    /// See [WordU]
    WordU(WordU),
    /// See [WordI]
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