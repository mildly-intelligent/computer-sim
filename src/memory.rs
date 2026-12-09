use crate::internal_prelude::*;

use std::fmt::{self, Display, UpperHex};

/// Number of bytes in ram.
/// Large enough to be accessed with a 16-bit address
pub const SIZE: usize = 2usize.pow(16);

/// Class to store the Random Access Memory.
/// Memory has three sections:
/// - $0x0000-$0x7FFF - Main memory
/// - $0x8000-$0xB999 - Stack memory
/// - $0xC000-$0xCFFD - Call Stack
/// - $0xCFFE-$0xCFFF - Call Stack Pointer
/// - $0xD000-$0xFFFF - Program memory
pub struct Ram(pub [u8; SIZE]);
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
    /// assert_eq!(ram.get_word(0x0050), 0x3742);
    /// ```
    pub fn get_word(&self, addr: u16) -> u16 {
        ((self.0[addr as usize + 1] as u16) << 8) + self.0[addr as usize] as u16
    }

    /// Gets an arbitrary number of bytes as a [Vec] starting at some `addr`
    /// ## Examples
    /// ```
    /// use computer::prelude::*;
    /// let mut ram = Ram::default();
    /// ram.store_string(0x3200, "mrraow~~");
    /// assert_eq!(ram.get_bytes(0x3200, 8), vec![b'm', b'r', b'r', b'a', b'o', b'w', b'~', b'~']);
    /// ```
    pub fn get_bytes(&self, addr: u16, bytes: usize) -> Vec<u8> {
        let addr = addr as usize;
        self.0.to_vec()[addr..addr+bytes].to_vec()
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
    /// ram.store_word(0x0050, computer::values::WordU::from(0x4237));
    /// assert_eq!(ram.get(0x0050), 0x37);
    /// assert_eq!(ram.get(0x0051), 0x42);
    /// ```
    pub fn store_word(&mut self, addr: u16, value: WordU) {
        self.0[addr as usize] = value.low();
        self.0[addr as usize + 1] = value.high();
    }

    /// Stores a list of bytes to memory starting at `addr`
    /// ## Example
    /// ```
    /// use computer::prelude::*;
    /// let mut ram = Ram::default();
    /// ram.store_bytes(0x0012, vec![3, 1, 4]);
    /// assert_eq!(ram.get_bytes(0x0012, 3), vec![3, 1, 4]);
    /// ```
    pub fn store_bytes(&mut self, addr: u16, bytes: Vec<u8>) {
        for (i, byte) in bytes.iter().enumerate() {
            self.store(i as u16 + addr, *byte);
        }
    }

    /// Stores a string into memory at a given `addr`.
    /// This function is a wrapper of [Ram::store_bytes] therefore usage is near identical.
    pub fn store_string(&mut self, addr: u16, string: impl ToString) {
        self.store_bytes(addr, string.to_string().chars().map(|a| a as u8).collect())
    }

    fn store_program_raw(&mut self, prog: Vec<u8>) {
        self.store_bytes(0xD000, prog);
    }

    /// Assembles and loads an asm script into the program ROM. See [crate::proc::assembler::assemble]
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
    fn get_call_stack_mem(&self) -> Chunk<0x0FFE> {
        Chunk {
            name: String::from("call stack"),
            data: self.0[0xC000..0xCFFE].try_into().unwrap(),
        }
    }
    fn get_program_mem(&self) -> Chunk<0x3000> {
        Chunk {
            name: String::from("program"),
            data: self.0[0xD000..0x10000].try_into().unwrap(),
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
        let call_stack = self.get_call_stack_mem();
        let pad_call_stack = if call_stack.is_empty() { "" } else { "\n\n" };
        let call_stack_ptr = if call_stack.is_empty() { String::new() } else { format!("=CALL STACK PTR: {}=", self.get_word(0xCFFE)) };
        let prog = self.get_program_mem();

        writeln!(f, "{main}{pad_main}{stack:04X}{pad_stack}{call_stack:04X}\n{call_stack_ptr}{pad_call_stack}{prog:#02X}")
    }
}
impl UpperHex for Ram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let main_mem = self.get_main_mem();
        fmt::UpperHex::fmt(&main_mem, f)?;
        if !main_mem.is_empty() { write!(f, "\n\n")? }

        let stack_mem = self.get_stack_mem();
        fmt::UpperHex::fmt(&stack_mem, f)?;
        if !stack_mem.is_empty() { write!(f, "\n\n")? }

        let call_stack_mem = self.get_call_stack_mem();
        fmt::UpperHex::fmt(&call_stack_mem, f)?;
        if !call_stack_mem.is_empty() { write!(f, "\n\n")? }
        
        // TODO: write call stack ptr
        
        fmt::UpperHex::fmt(&self.get_program_mem(), f)?;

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
        let mut end = self.end_nulls(true);
        if end < 5 { end = 0 }
        let mut start = self.end_nulls(false);
        if start < 5 { start = 0 }

        if end == N && start == N { start = 0; };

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
            format!("==START {}== \x1b[3m{start_cut} null bytes hidden...\x1b[0m\n", self.name.to_uppercase())
        } else {
            format!("==START {}==\n", self.name.to_uppercase())
        };
        let end = if end_cut > 0 {
            format!("==END {}== \x1b[3m...{end_cut} null bytes hidden\x1b[0m", self.name.to_uppercase())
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
            format!("==START {}== \x1b[3m{start_cut} null bytes hidden...\x1b[0m\n", self.name.to_uppercase())
        } else {
            format!("==START {}==\n", self.name.to_uppercase())
        };
        let end = if end_cut > 0 && end_cut!=start_cut {
            format!("==END {}== \x1b[3m...{end_cut} null bytes hidden\x1b[0m", self.name.to_uppercase())
        } else {
            format!("==END {}==", self.name.to_uppercase())
        };

        write!(f, "{start}{data}{end}")
    }
}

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
    /// use computer::prelude::*;
    /// let ax = Register { index: 0, high: 0x42, low: 0x37 };
    /// assert_eq!(ax.raw(), 0x3742);
    /// ```
    pub fn raw(self) -> u16 {
        ((self.low as u16) << 8) + self.high as u16
    }

    /// Sets the register to a [Word]
    /// ## Example
    /// ```
    /// use computer::prelude::*;
    /// let mut ax = Register { index: 0, high: 0x42, low: 0x37 };
    /// ax.set(0x1234.into());
    /// assert_eq!(ax.get(), 0x1234);
    /// ```
    pub fn set(&mut self, word: WordU) {
        self.high = word.high();
        self.low = word.low();
    }


    /// Gets the register's value as a [Word]
    /// ## Example
    /// ```
    /// use computer::prelude::*;
    /// let ax = Register { index: 0, high: 0x42, low: 0x37 };
    /// assert_eq!(ax.get(), 0x4237)
    /// ```
    pub fn get(self) -> WordU {
        WordU::new(self.low, self.high)
    }

    pub fn get_signed(self) -> WordI {
        WordI::new(self.low, self.high)
    }
}
impl std::fmt::Display for Register {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if f.alternate() {
            write!(f, "{}", self.get_signed())
        } else {
            write!(f, "{}", self.get())
        }
    }
}
impl std::fmt::UpperHex for Register {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if f.alternate() {
            let val = self.get_signed();
            let sign = val.sign();
            let magnitude: WordI = i16::from(val).unsigned_abs().into();
            write!(f, "{}0x{:02X}{:02X}", if sign { "-" } else { "" }, magnitude.high(), magnitude.low())
        } else {
            write!(f, "0x{:02X}{:02X}", self.high, self.low)
        }
    }
}
impl std::fmt::Binary for Register {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if f.alternate() {
            let val = self.get_signed();
            let sign = val.sign();
            let magnitude: WordI = i16::from(val).unsigned_abs().into();
            write!(f, "{}0b{:08b}_{:08b}", if sign { "-" } else { "" }, magnitude.high(), magnitude.low())
        } else {
            write!(f, "0b{:08b}_{:08b}", self.high, self.low)
        }
    }
}
impl Default for Register {
    fn default() -> Self {
        Self { index: 0xFF, high: 0x00, low: 0x00 }
    }
}
impl From<Register> for u16 {
    fn from(value: Register) -> u16 {
        ((value.high as u16) << 8) + value.low as u16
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

/// Flags that the CPU can set and read
#[derive(Debug, PartialEq)]
pub enum Flags {
    // --byte 1-- //
    /// Set when CMP has a == b
    EQ,
    /// Set when CMP has a > b
    GT,
    /// Set when CMP has a < b
    LT,
    /// Set when arithmetic results in an overflow
    OF,
    /// Set when arithmetic results in a zero
    ZF,
    // --byte 2-- //
    /// Set when %ax is signed
    AS,
    /// Set when %bx is signed
    BS,
    /// Set when %cx is signed
    CS,
    /// Set when %dx [crate::cpu::Cpu.ax] is signed
    DS,
}
impl Flags {
    /// Used to access sign of arbitrary register
    /// # Examples
    /// ```
    /// use computer::prelude::*;
    /// assert_eq!(Flags::RS << 2, Flags::CS)
    /// ```
    pub const RS: Flags = Self::AS;
}
impl From<Flags> for WordU {
    fn from(value: Flags) -> Self {
        WordU::from(match value {
            // Byte 1
            Flags::EQ => 0b0000_0000__0000_0001,
            Flags::GT => 0b0000_0000__0000_0010,
            Flags::LT => 0b0000_0000__0000_0100,
            Flags::OF => 0b0000_0000__0000_1000,
            Flags::ZF => 0b0000_0000__0001_0000,
            // Byte 2
            Flags::AS => 0b0000_0001__0000_0000,
            Flags::BS => 0b0000_0010__0000_0000,
            Flags::CS => 0b0000_0100__0000_0000,
            Flags::DS => 0b0000_1000__0000_0000,
        })
    }
}
impl TryFrom<u16> for Flags {
    type Error = ();

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        Ok(match value {
            // Byte 1
            0b0000_0000__0000_0001 => Flags::EQ,
            0b0000_0000__0000_0010 => Flags::GT,
            0b0000_0000__0000_0100 => Flags::LT,
            0b0000_0000__0000_1000 => Flags::OF,
            0b0000_0000__0001_0000 => Flags::ZF,
            // Byte 2
            0b0000_0001__0000_0000 => Flags::AS,
            0b0000_0010__0000_0000 => Flags::BS,
            0b0000_0100__0000_0000 => Flags::CS,
            0b0000_1000__0000_0000 => Flags::DS,

            _ => Err(())?
        })
    }
}
impl std::ops::Not for Flags {
    type Output = WordU;

    fn not(self) -> Self::Output {
        (!WordU::from(self)).into()
    }
}
impl core::ops::BitOr<Flags> for WordU {
    type Output = WordU;

    fn bitor(self, rhs: Flags) -> Self::Output {
        self | WordU::from(rhs)
    }
}
impl core::ops::BitAnd<Flags> for WordU {
    type Output = WordU;

    fn bitand(self, rhs: Flags) -> Self::Output {
        self & WordU::from(rhs)
    }
}
impl core::ops::Shl<u16> for Flags {
    type Output = Flags;

    fn shl(self, rhs: u16) -> Self::Output {
        (u16::from(WordU::from(self)) << rhs).try_into().unwrap()
    }
}