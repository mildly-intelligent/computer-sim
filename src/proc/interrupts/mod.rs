use crate::internal_prelude::*;

/// Functions called by the interrupt (moved to a module for brevity)
mod functions;

/// An action that halts the CPU and does some action.
/// Actions are 6-bit strings.
/// Available actions are split into sections by the first two bits
/// - `00` - Errors
/// - `01` - Warnings
/// - `10` - !!unused!!
/// - `11` - Functions acting on the `output` chunk in memory
pub enum Interrupt {
    Err0 =  0b000000,
    Err1 =  0b000001,
    Err2 =  0b000010,
    Err3 =  0b000011,
    Err4 =  0b000100,
    Err5 =  0b000101,
    Err6 =  0b000110,
    Err7 =  0b000111,
    Err8 =  0b001000,
    Err9 =  0b001001,
    ErrA =  0b001010,
    ErrB =  0b001011,
    ErrC =  0b001100,
    ErrD =  0b001101,
    ErrE =  0b001110,
    ErrF =  0b001111,

    Wrn0 =  0b010000,
    Wrn1 =  0b010001,
    Wrn2 =  0b010010,
    Wrn3 =  0b010011,
    Wrn4 =  0b010100,
    Wrn5 =  0b010101,
    Wrn6 =  0b010110,
    Wrn7 =  0b010111,
    Wrn8 =  0b011000,
    Wrn9 =  0b011001,
    WrnA =  0b011010,
    WrnB =  0b011011,
    WrnC =  0b011100,
    WrnD =  0b011101,
    WrnE =  0b011110,
    WrnF =  0b011111,

    /// Prints the contents of the output buffer
    Print = 0b110000,
    /// Prints the value of a register. Defaults to printing `%ax` or the index at `$0x6000`
    PrintReg = 0b110001,
    /// Prints the stack as a list of numbers. Defaults to decimal. If `$0x6000` is 1, use hex, if 2, use binary.
    PrintStack = 0b110010,
}

impl Interrupt {
    pub fn call(&self, cpu: &mut Cpu) -> Status {
        match self {
            Self::Err0 => Intr(ExitCode::Error(0x0)),
            Self::Err1 => Intr(ExitCode::Error(0x1)),
            Self::Err2 => Intr(ExitCode::Error(0x2)),
            Self::Err3 => Intr(ExitCode::Error(0x3)),
            Self::Err4 => Intr(ExitCode::Error(0x4)),
            Self::Err5 => Intr(ExitCode::Error(0x5)),
            Self::Err6 => Intr(ExitCode::Error(0x6)),
            Self::Err7 => Intr(ExitCode::Error(0x7)),
            Self::Err8 => Intr(ExitCode::Error(0x8)),
            Self::Err9 => Intr(ExitCode::Error(0x9)),
            Self::ErrA => Intr(ExitCode::Error(0xA)),
            Self::ErrB => Intr(ExitCode::Error(0xB)),
            Self::ErrC => Intr(ExitCode::Error(0xC)),
            Self::ErrD => Intr(ExitCode::Error(0xD)),
            Self::ErrE => Intr(ExitCode::Error(0xE)),
            Self::ErrF => Intr(ExitCode::Error(0xF)),

            Self::Wrn0 => Intr(ExitCode::Warning(0x0)),
            Self::Wrn1 => Intr(ExitCode::Warning(0x1)),
            Self::Wrn2 => Intr(ExitCode::Warning(0x2)),
            Self::Wrn3 => Intr(ExitCode::Warning(0x3)),
            Self::Wrn4 => Intr(ExitCode::Warning(0x4)),
            Self::Wrn5 => Intr(ExitCode::Warning(0x5)),
            Self::Wrn6 => Intr(ExitCode::Warning(0x6)),
            Self::Wrn7 => Intr(ExitCode::Warning(0x7)),
            Self::Wrn8 => Intr(ExitCode::Warning(0x8)),
            Self::Wrn9 => Intr(ExitCode::Warning(0x9)),
            Self::WrnA => Intr(ExitCode::Warning(0xA)),
            Self::WrnB => Intr(ExitCode::Warning(0xB)),
            Self::WrnC => Intr(ExitCode::Warning(0xC)),
            Self::WrnD => Intr(ExitCode::Warning(0xD)),
            Self::WrnE => Intr(ExitCode::Warning(0xE)),
            Self::WrnF => Intr(ExitCode::Warning(0xF)),

            Self::Print=> functions::print(cpu),
            Self::PrintReg => functions::print_reg(cpu),
            Self::PrintStack => functions::print_stack(cpu),
        }
    }
}
impl TryFrom<u8> for Interrupt {
    type Error = RuntimeError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            0b000000 => Self::Err0,
            0b000001 => Self::Err1,
            0b000010 => Self::Err2,
            0b000011 => Self::Err3,
            0b000100 => Self::Err4,
            0b000101 => Self::Err5,
            0b000110 => Self::Err6,
            0b000111 => Self::Err7,
            0b001000 => Self::Err8,
            0b001001 => Self::Err9,
            0b001010 => Self::ErrA,
            0b001011 => Self::ErrB,
            0b001100 => Self::ErrC,
            0b001101 => Self::ErrD,
            0b001110 => Self::ErrE,
            0b001111 => Self::ErrF,

            0b010000 => Self::Wrn0,
            0b010001 => Self::Wrn1,
            0b010010 => Self::Wrn2,
            0b010011 => Self::Wrn3,
            0b010100 => Self::Wrn4,
            0b010101 => Self::Wrn5,
            0b010110 => Self::Wrn6,
            0b010111 => Self::Wrn7,
            0b011000 => Self::Wrn8,
            0b011001 => Self::Wrn9,
            0b011010 => Self::WrnA,
            0b011011 => Self::WrnB,
            0b011100 => Self::WrnC,
            0b011101 => Self::WrnD,
            0b011110 => Self::WrnE,
            0b011111 => Self::WrnF,

            0b110000 => Self::Print,
            0b110001 => Self::PrintReg,
            0b110010 => Self::PrintStack,

            _ => Err(RuntimeError::UnknownInterrupt(value))?,
        })
    }
}