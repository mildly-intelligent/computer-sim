use crate::internal_prelude::*;

use std::fmt::{self, Display, UpperHex};

/// Number of bytes in ram.
/// Large enough to be accessed with a 16-bit address
pub const SIZE: usize = 2usize.pow(16);

// #region RAM
/// Class to store the Random Access Memory
/// $0x0000-$0x7FFF - Main memory
/// $0x8000-$0xB999 - Stack memory
/// $0xC000-$0xFFFF - Program memory
pub struct Ram([u8; SIZE]);
impl Ram {
    /// Gets the byte at `addr`
    /// ## Example
    /// ```
    /// let mut ram = computer::memory::Ram::default();
    /// ram.store(0x0050, 0x42);
    /// assert_eq!(ram.get(0x0050), 0x42);
    /// ```
    pub fn get(&self, addr: u16) -> u8 {
        self.0[addr as usize]
    }

    /// Gets the 16-bit value at `addr` (little-endian)
    /// ## Example
    /// ```
    /// let mut ram = computer::memory::Ram::default();
    /// ram.store(0x0050, 0x42);
    /// ram.store(0x0051, 0x37);
    /// assert_eq!(ram.get_word(0x0050), 0x4237);
    /// ```
    pub fn get_word(&self, addr: u16) -> u16 {
        ((self.0[addr as usize] as u16) << 8) + self.0[addr as usize + 1] as u16
    }

    /// Reads two-byte value at `addr` into the register `reg`
    #[deprecated]
    pub fn load_reg(&self, addr:u16, reg: &mut Register) {
        reg.low = self.get(addr);
        reg.high = self.get(addr+1);
    }

    /// Stores a byte `value` at some `addr`
    /// ## Example
    /// ```
    /// let mut ram = computer::memory::Ram::default();
    /// ram.store(0x0050, 0x42);
    /// assert_eq!(ram.get(0x0050), 0x42);
    /// ```
    pub fn store(&mut self, addr: u16, value: u8) {
        self.0[addr as usize] = value;
    }

    /// Stores a two-byte `value` at `addr`
    /// ## Example
    /// ```
    /// let mut ram = computer::memory::Ram::default();
    /// ram.store_word(0x0050, computer::values::Word::from(0x4237));
    /// assert_eq!(ram.get(0x0050), 0x37);
    /// assert_eq!(ram.get(0x0051), 0x42);
    /// ```
    pub fn store_word(&mut self, addr: u16, value: Word) {
        self.0[addr as usize] = value.low();
        self.0[addr as usize + 1] = value.high();
    }

    pub fn store_bytes(&mut self, addr: u16, bytes: Vec<u8>) {
        for (i, byte) in bytes.iter().enumerate() {
            self.store(i as u16 + addr, *byte);
        }
    }
    pub fn store_string(&mut self, addr: u16, string: impl ToString) {
        self.store_bytes(addr, string.to_string().chars().map(|a| a as u8).collect())
    }

    fn store_program_raw(&mut self, prog: Vec<u8>) {
        self.store_bytes(0xC000, prog);
    }

    pub fn store_program(&mut self, asm: String) -> Result<(), AssemblerError> {
        let prog = crate::proc::assembler::assemble(asm)?;
        self.store_program_raw(prog);
        Ok(())
    }

    fn get_main_mem(&self) -> Chunk<0x8000> {
        Chunk {
            name: String::from("main"),
            data: self.0[0x0000..0x8000].try_into().unwrap(),
        }
    }
    fn get_stack_mem(&self) -> Chunk<0x4000> {
        Chunk {
            name: String::from("stack"),
            data: self.0[0x8000..0xC000].try_into().unwrap(),
        }
    }
    fn get_program_mem(&self) -> Chunk<0x4000> {
        Chunk {
            name: String::from("program"),
            data: self.0[0xC000..0x10000].try_into().unwrap(),
        }
    }
}
impl Default for Ram {
    fn default() -> Self {
        Self([0; SIZE])
    }
}
impl Display for Ram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let main = self.get_main_mem();
        let pad_main = if main.is_empty() { "" } else { "\n\n" };
        let stack = self.get_stack_mem();
        let pad_stack = if stack.is_empty() { "" } else { "\n\n" };
        let prog = self.get_program_mem();

        writeln!(f, "==START RAM===\n{main}{pad_main}{stack}{pad_stack}{prog}\n==END RAM==")
    }
}
impl UpperHex for Ram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "===START RAM===\n")?;
        let main_mem = self.get_main_mem();
        fmt::UpperHex::fmt(&main_mem, f)?;
        if !main_mem.is_empty() { write!(f, "\n\n")? }

        let stack_mem = self.get_stack_mem();
        fmt::UpperHex::fmt(&stack_mem, f)?;
        if !stack_mem.is_empty() { write!(f, "\n\n")? }
        
        fmt::UpperHex::fmt(&self.get_program_mem(), f)?;
        write!(f, "\n===END RAM===")?;

        Ok(())
    }
}

struct Chunk<const N: usize> {
    name: String,
    data: [u8; N],
}
impl<const N: usize> Chunk<N> {
    fn end_nulls(&self, rev: bool) -> usize {
        let iter: Vec<_> = if rev {
            self.data.iter().rev().collect()
        } else {
            self.data.iter().collect()
        };

        for (i, byte) in iter.iter().enumerate() {
            if **byte != 0x00 { return i; }
        }

        N
    }

    fn nulls(&self) -> (usize, usize) {
        let end = self.end_nulls(true);
        let mut start = self.end_nulls(false);
        if end == start { start = 0; };

        (start, end)
    }

    pub fn is_empty(&self) -> bool { self.nulls() == (0, N) }

    fn trimmed(&self) -> Vec<u8> {
        let (start, end) = self.nulls();

        let data = self.data.to_vec();
        data[start..(data.len()-end)].to_vec()
    }
}
impl<const N: usize> Display for Chunk<N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_empty() { return Ok(()) }

        let data: String = self.trimmed().iter().map(|byte: &u8| char::from_u32(
            if *byte < b' ' { *byte as u32 + 0x2400 }
            else { *byte as u32 }
        ).unwrap().to_string()).collect();

        let data = if data.len() != 0 { data + "\n" } else { data };
        let (start_cut, end_cut) = self.nulls();

        let start = if start_cut > 0 {
            format!("==START {}== {start_cut} null bytes hidden...\n", self.name.to_uppercase())
        } else {
            format!("==START {}==\n", self.name.to_uppercase())
        };
        let end = if end_cut > 0 {
            format!("==END {}== ...{end_cut} null bytes hidden", self.name.to_uppercase())
        } else {
            format!("==END {}==", self.name.to_uppercase())
        };

        write!(f, "{start}{data}{end}")
    }
}
impl<const N: usize> UpperHex for Chunk<N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_empty() { return Ok(()) }

        let digits = f.width().unwrap_or(2);
        let data = self.trimmed();
        let data = match digits {
            2 => {
                let mut out = String::new();
                for byte in data {
                    out.push_str(&*(if f.alternate() { format!("0x{byte:02X} ") } else { format!("{byte:02X} ") }));
                }
                out
            }
            4 => {
                let (data, extra) = data.as_chunks::<2>();
                let mut out = String::new();
                for byte in data {
                    let byte = ((byte[0] as u16) << 8) + byte[1] as u16;
                    out.push_str(&*(if f.alternate() { format!("0x{byte:04X} ") } else { format!("{byte:04X} ") }));
                }
                if !extra.is_empty() {
                    let byte = extra[0];
                    out.push_str(&*(if f.alternate() { format!("0x{byte:02X}__ ") } else { format!("{byte:02X} ") }));
                }
                out
            }
            _ => panic!(),
        };

        let data = if data.len() != 0 { data + "\n" } else { data };
        let (start_cut, end_cut) = self.nulls();

        let start = if start_cut > 0 && end_cut!=start_cut {
            format!("==START {}== {start_cut} null bytes hidden...\n", self.name.to_uppercase())
        } else {
            format!("==START {}==\n", self.name.to_uppercase())
        };
        let end = if end_cut > 0 && end_cut!=start_cut {
            format!("==END {}== ...{end_cut} null bytes hidden", self.name.to_uppercase())
        } else {
            format!("==END {}==", self.name.to_uppercase())
        };

        write!(f, "{start}{data}{end}")
    }
}
// #endregion

// #region Registers
/// A two-byte value
#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Register {
    /// Index of the register in the CPU.
    /// Example: `%ax` = `0`
    pub index: u8,
    /// High byte in the register
    pub high: u8,
    /// Low byte in the register
    pub low: u8,
}
impl Register {
    pub fn new(index: u8) -> Self {
        Self { index, ..Default::default() }
    }

    /// Gets the bytes in little-endian form
    /// ## Example
    /// ```
    /// let ax = computer::memory::Register { index: 0, high: 0x42, low: 0x37 };
    /// assert_eq!(ax.raw(), 0x3742);
    /// ```
    pub fn raw(self) -> u16 {
        ((self.low as u16) << 8) + self.high as u16
    }

    pub fn set(&mut self, word: Word) {
        self.high = word.high();
        self.low = word.low();
    }

    pub fn get(self) -> Word {
        Word::new(self.low, self.high)
    }
}
impl std::fmt::Display for Register {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "0x{:02X}{:02X}", self.low, self.high)
    }
}
impl Default for Register {
    fn default() -> Self {
        Self { index: 0xFF, high: 0x00, low: 0x00 }
    }
}
impl From<Register> for u16 {
    fn from(value: Register) -> u16 {
        value.high as u16 * 0x100 + value.low as u16
    }
}
impl From<u16> for Register {
    fn from(value: u16) -> Register {
        Register {
            index: 0xFF,
            high: ((value & 0xFF00) >> 8) as u8,
            low: (value & 0x00FF) as u8
        }
    }
}
impl core::ops::Add<u16> for Register {
    type Output = Register;

    fn add(self, rhs: u16) -> Self::Output {
        Self::from(u16::from(self) + rhs)
    }
}
impl core::ops::AddAssign<u16> for Register {
    fn add_assign(&mut self, rhs: u16) {
        *self = *self + rhs;
    }
}

/// Flags for the flag register taken from https://en.wikibooks.org/wiki/X86_Assembly/X86_Architecture#Memory
pub enum Flags {
    /// Carry flag
    CF,
    // 1
    /// Parity flag
    PF,
    // 0
    /// Adjust flag
    AF,
    // 0
    /// Zero flag
    ZF,
    /// Sign flag
    SF,
    /// Trap flag
    TF,
    /// Interrupt flag
    IF,
    /// Direction flag
    DF,
    /// Overflow flag
    OF,
    // 00
    /// Nested Task flag
    NT,
    // 0
}
impl From<Flags> for u16 {
    fn from(value: Flags) -> Self {
        match value {
            Flags::CF =>    0b00000000_00000001, 
            Flags::PF =>    0b00000000_00000100,
            Flags::AF =>    0b00000000_00010000,
            Flags::ZF =>    0b00000000_01000000,
            Flags::SF =>    0b00000000_10000000,
            Flags::TF =>    0b00000001_00000000,
            Flags::IF =>    0b00000010_00000000,
            Flags::DF =>    0b00000100_00000000,
            Flags::OF =>    0b00001000_00000000,
            Flags::NT =>    0b01000000_00000000,
        }
    }
}
impl core::ops::BitOr<Flags> for Register {
    type Output = Register;

    fn bitor(self, rhs: Flags) -> Self::Output {
        (u16::from(self) | u16::from(rhs)).into()
    }
}
// #endregion