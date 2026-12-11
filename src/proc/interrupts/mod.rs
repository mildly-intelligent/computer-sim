use crate::internal_prelude::*;

/// Functions called by the interrupt (moved to a module for brevity)
mod functions;

/// An action that halts the CPU and does some action.
/// Actions are 5-bit strings.
/// Available actions are split into sections by the first bit
/// - `0` - General purpose errors
/// - `1` - Functions acting on the `output` chunk in memory
#[non_exhaustive]
pub enum Interrupt {
    Err0 =  0b00000,
    Err1 =  0b00001,
    Err2 =  0b00010,
    Err3 =  0b00011,
    Err4 =  0b00100,
    Err5 =  0b00101,
    Err6 =  0b00110,
    Err7 =  0b00111,
    Err8 =  0b01000,
    Err9 =  0b01001,
    ErrA =  0b01010,
    ErrB =  0b01011,
    ErrC =  0b01100,
    ErrD =  0b01101,
    ErrE =  0b01110,
    ErrF =  0b01111,

    PRINT = 0b10000,
}

impl Interrupt {
    pub fn call(&self, cpu: &mut Cpu) -> Status {
        match self {
            Self::Err0 => Intr(InterruptError(0x0)),
            Self::Err1 => Intr(InterruptError(0x1)),
            Self::Err2 => Intr(InterruptError(0x2)),
            Self::Err3 => Intr(InterruptError(0x3)),
            Self::Err4 => Intr(InterruptError(0x4)),
            Self::Err5 => Intr(InterruptError(0x5)),
            Self::Err6 => Intr(InterruptError(0x6)),
            Self::Err7 => Intr(InterruptError(0x7)),
            Self::Err8 => Intr(InterruptError(0x8)),
            Self::Err9 => Intr(InterruptError(0x9)),
            Self::ErrA => Intr(InterruptError(0xA)),
            Self::ErrB => Intr(InterruptError(0xB)),
            Self::ErrC => Intr(InterruptError(0xC)),
            Self::ErrD => Intr(InterruptError(0xD)),
            Self::ErrE => Intr(InterruptError(0xE)),
            Self::ErrF => Intr(InterruptError(0xF)),

            Self::PRINT => functions::PRINT(cpu),
        }
    }
}
impl TryFrom<u8> for Interrupt {
    type Error = RuntimeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            0b00000 => Self::Err0,
            0b00001 => Self::Err1,
            0b00010 => Self::Err2,
            0b00011 => Self::Err3,
            0b00100 => Self::Err4,
            0b00101 => Self::Err5,
            0b00110 => Self::Err6,
            0b00111 => Self::Err7,
            0b01000 => Self::Err8,
            0b01001 => Self::Err9,
            0b01010 => Self::ErrA,
            0b01011 => Self::ErrB,
            0b01100 => Self::ErrC,
            0b01101 => Self::ErrD,
            0b01110 => Self::ErrE,
            0b01111 => Self::ErrF,

            0b10000 => Self::PRINT,
            _ => Err(RuntimeError::UnknownInterrupt(value))?,
        })
    }
}