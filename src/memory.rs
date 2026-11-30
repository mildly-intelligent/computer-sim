use crate::cpu::Value16;

use std::fmt::Display;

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
    /// ram.store_word(0x0050, computer::cpu::Value16::from(0x4237));
    /// assert_eq!(ram.get(0x0050), 0x37);
    /// assert_eq!(ram.get(0x0051), 0x42);
    /// ```
    pub fn store_word(&mut self, addr: u16, value: Value16) {
        self.0[addr as usize] = value.low;
        self.0[addr as usize + 1] = value.high;
    }

    fn store_program_raw(&mut self, prog: Vec<u8>) {
        for (addr, byte) in prog.iter().enumerate() {
            self.store(addr as u16 + 0xC000, *byte);
        }
    }

    pub fn store_program(&mut self, asm: String) -> Result<(), crate::proc::assembler::Error> {
        let prog = crate::proc::assembler::assemble(asm)?;
        self.store_program_raw(prog);
        Ok(())
    }

    pub fn get_main_mem(&self) -> Vec<u8> {
        self.0[0x0000..0x8000].to_vec()
    }
    pub fn get_stack_mem(&self) -> Vec<u8> {
        self.0[0x8000..0xC000].to_vec()
    }
    pub fn get_program_mem(&self) -> Vec<u8> {
        self.0[0xC000..0x10000].to_vec()
    }
}
impl Default for Ram {
    fn default() -> Self {
        Self([0; SIZE])
    }
}
impl Display for Ram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ext_ascii = |ascii: &u8| char::from_u32(
            if *ascii < b' ' { *ascii as u32 + 0x2400 }
            else { *ascii as u32 }
        ).unwrap();
        let format = |bytes: Vec<u8>| {
            let data = bytes.iter()
                .map(ext_ascii)
                .collect::<String>();
            let data = data.trim_end_matches('␀').to_owned();
            let cut = format!("{} NUL bytes hidden", (bytes.len() - data.len()).to_string());
            (data, cut)
        };

    
        let (main_data, main_cut) = format(self.get_main_mem());
        let (stack_data, stack_cut) = format(self.get_stack_mem());
        let (prog_data, prog_cut) = format(self.get_program_mem());

        writeln!(f, "==START RAM==\n{main_data}\n==END RAM== {main_cut}")?;
        writeln!(f, "==START STACK==\n{stack_data}\n==END STACK== {stack_cut}")?;
        writeln!(f, "==START PROGRAM==\n{prog_data}\n==END PROGRAM== {prog_cut}")?;

        Ok(())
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
    /// Gets the bytes in little-endian form
    /// ## Example
    /// ```
    /// let ax = computer::memory::Register { index: 0, high: 0x42, low: 0x37 };
    /// assert_eq!(ax.raw(), 0x3742);
    /// ```
    pub fn raw(self) -> u16 {
        ((self.low as u16) << 8) + self.high as u16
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
    /// I/O Privilege level (low)
    IOPLL,
    /// I/O Privilege level (high)
    IOPLH,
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
            Flags::IOPLL => 0b00010000_00000000,
            Flags::IOPLH => 0b00100000_00000000,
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