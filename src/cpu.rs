#![allow(unsafe_op_in_unsafe_fn)]

use std::fmt::Display;

use crate::internal_prelude::*;
// use crate::memory::Flags;
// use crate::{memory::{Ram, Register}, proc::{IS, InstructionCall}};

pub(crate) mod registers {
    /// Index of the `%ax` register
    pub const AX: u8 = 0;
    /// Index of the `%bx` register
    pub const BX: u8 = 1;
    /// Index of the `%cx` register
    pub const CX: u8 = 2;
    /// Index of the `%dx` register
    pub const DX: u8 = 3;
    /// Index of the `%sp` register
    pub const SP: u8 = 4;
    /// Index of the `%ip` register
    pub const IP: u8 = 5;
    /// Index of the `%flags` register
    pub const FLAGS: u8 = 6;
}
use registers::*;

/// CPU state container
pub struct Cpu {
    /// Cpu's RAM
    pub ram: Ram,

    /// Accumulator register (result of ALU)
    ax: Register,
    /// General purpose register X
    bx: Register,
    /// General purpose register Y
    cx: Register,
    /// General purpose register Z
    dx: Register,
    /// Stack pointer register
    sp: Register,
    /// Instruction pointer register
    ip: Register,
    /// Program state
    flags: Register,

    /// Stores a list of bytes per line of the cpu
    prog_len_: Vec<usize>,
}
#[allow(non_snake_case)]
impl Cpu {
    /// Gets the CPU's nth register
    /// ## Example
    /// ```
    /// use computer::prelude::*;
    /// let mut cpu = Cpu::default();
    /// cpu.set_reg(CX, 453.into());
    /// assert_eq!(cpu.get_reg(CX), 453);
    /// ```
    pub fn get_reg(&self, index: u8) -> WordU {
        match index {
            AX => self.ax.get(),
            BX => self.bx.get(),
            CX => self.cx.get(),
            DX => self.dx.get(),
            SP => self.sp.get(),
            IP => self.ip.get(),
            FLAGS => self.flags.get(),
            _ => panic!(),
        }
    }

    /// Gets the CPU's nth register as a signed value
    /// ## Example
    /// ```
    /// use computer::prelude::*;
    /// let mut cpu = Cpu::default();
    /// cpu.set_reg_signed(CX, (-53i16).into());
    /// assert_eq!(cpu.get_reg_signed(CX), -53);
    /// ```
    pub fn get_reg_signed(&self, index: u8) -> WordI {
        WordI::from_raw(self.get_reg(index))
    }

    /// Clears all flags set by the CPU
    pub fn clear_flags(&mut self) {
        self.set_reg(FLAGS, 0.into());
    }

    /// Sets the CPU's nth register to some `value`
    pub fn set_reg(&mut self, index: u8, word: WordU) {
        match index {
            AX => self.ax.set(word),
            BX => self.bx.set(word),
            CX => self.cx.set(word),
            DX => self.dx.set(word),
            SP => self.sp.set(word),
            IP => self.ip.set(word),
            FLAGS => self.flags.set(word),
            _ => panic!(),
        }
        if (AX..=DX).contains(&index) { self.unset_flag(Flags::RS << index.into()); }
    }

    /// Sets the CPU's nth register to some signed value
    pub fn set_reg_signed(&mut self, index: u8, word: WordI) {
        match index {
            AX => self.ax.set_signed(word),
            BX => self.bx.set_signed(word),
            CX => self.cx.set_signed(word),
            DX => self.dx.set_signed(word),
            _ => panic!(),
        }
        if (AX..=DX).contains(&index) { self.set_flag(Flags::RS << index.into()); }
    }

    /// Gets the value of a given flag. See [Flags] for a list of flags
    /// ## Examples
    /// ```
    /// use computer::prelude::*;
    /// let mut cpu = Cpu::default();
    /// cpu.set_flag(Flags::OF);
    /// assert_eq!(cpu.get_flag(Flags::OF), true)
    /// ```
    pub fn get_flag(&mut self, flag: Flags) -> bool { self.flags.get() & flag != 0 }
    /// Sets a given flag to 1. See [Flags] for a list of flags
    /// ## Examples
    /// ```
    /// use computer::prelude::*;
    /// let mut cpu = Cpu::default();
    /// cpu.set_flag(Flags::OF);
    /// assert_eq!(cpu.get_flag(Flags::OF), true)
    /// ```
    pub fn set_flag(&mut self, flag: Flags) { self.set_reg(FLAGS, self.get_reg(FLAGS) | flag) }
    /// Sets a given flag to 0, see [Cpu::set_flag] for usage
    pub fn unset_flag(&mut self, flag: Flags) { self.set_reg(FLAGS, self.get_reg(FLAGS) & !flag) }



    fn store_program_raw(&mut self, prog: Vec<u8>) {
        unsafe { self.ram.store_bytes_unchecked(0xD000, prog); }
    }
    /// Assembles and loads an asm script into the program ROM. See [crate::proc::assembler::assemble]
    pub fn store_program(&mut self, asm: String) -> Result<(), AssemblerError> {
        let prog = crate::proc::assembler::assemble(&asm)?;
        self.prog_len_ = crate::proc::assembler::assemble_lines(&asm)?;
        self.store_program_raw(prog);
        Ok(())
    }

    fn get_line(&self) -> Option<u16> {
        let addr: u16 = self.get_reg(IP).into();
        let mut total = 4; // Start at 4 to account for `JMP _start`
        for (i, len) in self.prog_len_.iter().enumerate() {
            total += len;
            if total >= addr as usize { return Some(i as u16) }
        }

        None
    }

    fn fail(&self, e: RuntimeError) -> Status {
        Fail(self.get_line().unwrap(), e)
    }

    unsafe fn ADD(&mut self, Args2(a,b): Args2) -> Status {
        let (a, signed) = match a {
            Value::Reg(index) => (index, false),
            Value::RegI(index) => (index, true),
            other => return self.fail(RuntimeError::TypeError(other)),
        };
        if signed {
            let a_val = WordI::from_raw(self.get_reg(a));
            let b = match b {
                Value::RegI(reg) => self.get_reg_signed(reg),
                Value::Addr(adr) => self.ram.get_word_unchecked(adr.into()).into(),
                Value::RegAddr(reg) => self.ram.get_word_unchecked(self.get_reg(reg).into()).into(),
                Value::ImmI(imm) => imm,
                other => return self.fail(RuntimeError::TypeError(other)),
            };

            let result = i16::from(a_val) as i32 + i16::from(b) as i32;

            if result > i16::MAX.into() {
                self.set_flag(Flags::OF);
                self.set_reg(a, WordI::from((result % (i16::MAX as i32)) as i16).raw().into());
            } else if result < i16::MIN.into() {
                self.set_flag(Flags::OF);
                self.set_reg(a, WordI::from(-(-result % -(i16::MIN as i32)) as i16).raw().into());
            } else {
                self.set_reg(a, (a_val + b).raw().into());
            }
        } else {
            let a_val = self.get_reg(a);
            let b = match b {
                Value::Reg(reg) => self.get_reg(reg),
                Value::Addr(adr) => self.ram.get_word_unchecked(adr.into()).into(),
                Value::RegAddr(reg) => self.ram.get_word_unchecked(self.get_reg(reg).into()).into(),
                Value::Imm(imm) => imm,
                other => return self.fail(RuntimeError::TypeError(other)),
            };

            let result = u16::from(a_val) as u32 + u16::from(b) as u32;

            if result > u16::MAX.into() {
                self.set_flag(Flags::OF);
                self.set_reg(a, ((result % (u16::MAX as u32)) as u16).into());
            } else {
                self.set_reg(a, a_val + b);
            }
        }

        Pass
    }
    unsafe fn CMP(&mut self, Args2(a, b): Args2) -> Status {
        let (a, signed) = match a {
            Value::Reg(reg)  => (self.get_reg(reg), false),
            Value::Addr(adr) => (self.ram.get_word_unchecked(adr.into()).into(), false),
            Value::RegAddr(reg) => (self.ram.get_word_unchecked(self.get_reg(reg).into()).into(), false),
            Value::Imm(imm) => (imm, false),
            Value::RegI(index) => (self.get_reg(index), true),
            Value::ImmI(imm) => (imm.raw().into(), true),
            // other => return self.fail(RuntimeError::TypeError(other)),
        };
        let (a, b) = if signed {
            let b = match b {
                Value::RegI(reg)  => self.get_reg_signed(reg),
                Value::Addr(adr) => self.ram.get_word_unchecked(adr.into()).into(),
                Value::RegAddr(reg) => self.ram.get_word_unchecked(self.get_reg(reg).into()).into(),
                Value::ImmI(imm) => imm,
                other => return self.fail(RuntimeError::TypeError(other)),
            };
            (i16::from(WordI::from_raw(a)) as i32, i16::from(b) as i32)
        } else {
            let b = match b {
                Value::Reg(reg)  => self.get_reg(reg),
                Value::Addr(adr) => self.ram.get_word_unchecked(adr.into()).into(),
                Value::RegAddr(reg) => self.ram.get_word_unchecked(self.get_reg(reg).into()).into(),
                Value::Imm(imm) => imm,
                other => return self.fail(RuntimeError::TypeError(other)),
            };
            (u16::from(a) as i32, u16::from(b) as i32)
        };

        if a == b { self.set_flag(Flags::EQ); }
        else if a > b { self.set_flag(Flags::GT); }
        else if a < b { self.set_flag(Flags::LT); }

        Pass
    }
    unsafe fn DEC(&mut self, Args1(a): Args1) -> Status {
        let a = match a {
            Value::Reg(index) => index,
            other => return self.fail(RuntimeError::TypeError(other)),
        };
        self.set_reg(a, self.get_reg(a) - 1);

        Pass
    }
    unsafe fn HLT(&mut self, _: Args0) -> Status { Halt }
    unsafe fn INC(&mut self, Args1(a): Args1) -> Status {
        let a = match a {
            Value::Reg(index) => index,
            other => return self.fail(RuntimeError::TypeError(other)),
        };
        self.set_reg(a, self.get_reg(a) + 1);

        Pass
    }
    unsafe fn INT(&mut self, Args1(a): Args1) -> Status {
        let a: u16 = match a {
            Value::Imm(value) => value.into(),
            other => return self.fail(RuntimeError::TypeError(other)),
        };

        Interrupt::try_from(a as u8)
            .and_then(|a| Ok(a.call(self)))
            .unwrap_or_else(|a| self.fail(a))
    }
    unsafe fn JMP(&mut self, Args1(a): Args1) -> Status {
        let ip = match a {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Imm(imm) => imm,
            Value::Addr(addr) => self.ram.get_word_unchecked(addr.into()).into(),
            Value::RegAddr(reg) => self.ram.get_word_unchecked(self.get_reg(reg).into()).into(),
            other => return self.fail(RuntimeError::TypeError(other)),
        };
        self.set_reg(IP, ip);

        Pass
    }
    unsafe fn JE(&mut self, Args1(a): Args1) -> Status {
        if !self.get_flag(Flags::EQ) { return Pass }
        self.unset_flag(Flags::EQ);
        

        let ip = match a {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Imm(imm) => imm,
            Value::Addr(addr) => self.ram.get_word_unchecked(addr.into()).into(),
            Value::RegAddr(reg) => self.ram.get_word_unchecked(self.get_reg(reg).into()).into(),
            other => return self.fail(RuntimeError::TypeError(other)),
        };
        self.set_reg(IP, ip);

        Pass
    }
    unsafe fn JNE(&mut self, Args1(a): Args1) -> Status {
        if self.get_flag(Flags::EQ) { return Pass }
        self.unset_flag(Flags::EQ);
        

        let ip = match a {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Imm(imm) => imm,
            Value::Addr(addr) => self.ram.get_word_unchecked(addr.into()).into(),
            Value::RegAddr(reg) => self.ram.get_word_unchecked(self.get_reg(reg).into()).into(),
            other => return self.fail(RuntimeError::TypeError(other)),
        };
        self.set_reg(IP, ip);

        Pass
    }
    unsafe fn JG(&mut self, Args1(a): Args1) -> Status {
        if !self.get_flag(Flags::GT) { return Pass }
        self.unset_flag(Flags::GT);

        let ip = match a {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Imm(imm) => imm,
            Value::Addr(addr) => self.ram.get_word_unchecked(addr.into()).into(),
            Value::RegAddr(reg) => self.ram.get_word_unchecked(self.get_reg(reg).into()).into(),
            other => return self.fail(RuntimeError::TypeError(other)),
        };
        self.set_reg(IP, ip);

        Pass
    }
    unsafe fn JL(&mut self, Args1(a): Args1) -> Status {
        if !self.get_flag(Flags::LT) { return Pass }
        self.unset_flag(Flags::LT);

        let ip = match a {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Imm(imm) => imm,
            Value::Addr(addr) => self.ram.get_word_unchecked(addr.into()).into(),
            Value::RegAddr(reg) => self.ram.get_word_unchecked(self.get_reg(reg).into()).into(),
            other => return self.fail(RuntimeError::TypeError(other)),
        };
        self.set_reg(IP, ip);

        Pass
    }
    unsafe fn JO(&mut self, Args1(a): Args1) -> Status {
        if !self.get_flag(Flags::OF) { return Pass }
        self.unset_flag(Flags::OF);

        let ip = match a {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Imm(imm) => imm,
            Value::Addr(addr) => self.ram.get_word_unchecked(addr.into()).into(),
            Value::RegAddr(reg) => self.ram.get_word_unchecked(self.get_reg(reg).into()).into(),
            other => return self.fail(RuntimeError::TypeError(other)),
        };
        self.set_reg(IP, ip);

        Pass
    }
    unsafe fn JZ(&mut self, Args1(a): Args1) -> Status {
        if !self.get_flag(Flags::ZF) { return Pass }
        self.unset_flag(Flags::ZF);

        let ip = match a {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Imm(imm) => imm,
            Value::Addr(addr) => self.ram.get_word_unchecked(addr.into()).into(),
            Value::RegAddr(reg) => self.ram.get_word_unchecked(self.get_reg(reg).into()).into(),
            other => return self.fail(RuntimeError::TypeError(other)),
        };
        self.set_reg(IP, ip);

        Pass
    }
    unsafe fn MOV(&mut self, Args2(a, b): Args2) -> Status {
        match a {
            Value::Reg(regA) => {
                self.unset_flag(Flags::RS << regA as u16);
                match b {
                    Value::Reg(regB) => self.set_reg(regA, self.get_reg(regB)),
                    Value::Imm(imm) => self.set_reg(regA, imm.into()),
                    Value::Addr(addr) => self.set_reg(regA, self.ram.get_word_unchecked(addr.into()).into()),
                    other => return self.fail(RuntimeError::TypeError(other)),
                }
            },
            Value::RegI(regA) => {
                self.set_flag(Flags::RS << regA as u16);
                match b {
                    Value::RegI(regB) => self.set_reg(regA, self.get_reg(regB)),
                    Value::ImmI(imm) => self.set_reg(regA, imm.raw().into()),
                    Value::Addr(addr) => self.set_reg(regA, self.ram.get_word_unchecked(addr.into()).into()),
                    other => return self.fail(RuntimeError::TypeError(other)),
                }
            }
            Value::Addr(addr) => {
                match b {
                    Value::Reg(regB)   => self.ram.store_word_unchecked(addr.into(), self.get_reg(regB).into()),
                    Value::RegI(regB)  => self.ram.store_word_unchecked(addr.into(), self.get_reg(regB)),
                    Value::Imm(imm)  => self.ram.store_word_unchecked(addr.into(), imm.into()),
                    Value::ImmI(imm) => self.ram.store_word_unchecked(addr.into(), imm.raw().into()),
                    other => return self.fail(RuntimeError::TypeError(other)),
                }
            },
            Value::RegAddr(index) => {
                let addr = self.get_reg(index);
                match b {
                    Value::Reg(regB)   => self.ram.store_word_unchecked(addr.into(), self.get_reg(regB).into()),
                    Value::RegI(regB)  => self.ram.store_word_unchecked(addr.into(), self.get_reg(regB)),
                    Value::Imm(imm)  => self.ram.store_word_unchecked(addr.into(), imm.into()),
                    Value::ImmI(imm) => self.ram.store_word_unchecked(addr.into(), imm.raw().into()),
                    other => return self.fail(RuntimeError::TypeError(other)),
                }
            },
            other => return self.fail(RuntimeError::TypeError(other)),
        }

        Pass
    }
    // pub unsafe fn NEG(&mut self) {todo!()}
    unsafe fn NOP(&mut self, _: Args0) -> Status { Pass }
    unsafe fn POP(&mut self, Args1(a): Args1) -> Status {
        self.set_reg(SP, self.get_reg(SP)-2);
        if self.get_reg(SP) < 0x8000 { return self.fail(RuntimeError::PopEmptyStack) }

        let val = self.ram.get_word_unchecked(self.sp.into()).into();
        match a {
            Value::Reg(index)  => self.set_reg(index, val),
            Value::Addr(addr) => self.ram.store_word_unchecked(addr.into(), val),
            other => return self.fail(RuntimeError::TypeError(other)),
        }


        Pass
    }
    unsafe fn PUSH(&mut self, Args1(a): Args1) -> Status {
        let a = match a {
            Value::Reg(index)  => self.get_reg(index),
            Value::Addr(addr) => self.ram.get_word_unchecked(addr.into()).into(),
            Value::RegAddr(index) => self.ram.get_word_unchecked(self.get_reg(index).into()).into(),
            Value::Imm(value) => value,
            other => return self.fail(RuntimeError::TypeError(other)),
        };
        if self.sp.get() >= 0xC000 { return self.fail(RuntimeError::StackOverflow) }
        unsafe { self.ram.store_word_unchecked((self.get_reg(SP)).into(), a); }
        self.set_reg(SP, self.get_reg(SP)+2);

        Pass
    }
    unsafe fn REM(&mut self, Args2(a,b): Args2) -> Status {
        let a = match a {
            Value::Reg(index) => index,
            other => return self.fail(RuntimeError::TypeError(other)),
        };
        let a_val = self.get_reg(a);
        let b = match b {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Addr(adr) => self.ram.get_word_unchecked(adr.into()).into(),
            Value::RegAddr(reg) => self.ram.get_word_unchecked(self.get_reg(reg).into()).into(),
            Value::Imm(imm) => imm,
            other => return self.fail(RuntimeError::TypeError(other)),
        };

        

        self.set_reg(a, a_val % b);

        Pass
    }
    unsafe fn SUB(&mut self, Args2(a,b): Args2) -> Status {
        let (a, signed) = match a {
            Value::Reg(index) => (index, false),
            Value::RegI(index) => (index, true),
            other => return self.fail(RuntimeError::TypeError(other)),
        };
        if signed {
            let a_val = WordI::from_raw(self.get_reg(a));
            let b = match b {
                Value::RegI(reg) => WordI::from_raw(self.get_reg(reg)),
                Value::Addr(adr) => WordI::from_raw(self.ram.get_word_unchecked(adr.into()).into()),
                Value::RegAddr(reg) => self.ram.get_word_unchecked(self.get_reg(reg).into()).into(),
                Value::ImmI(imm) => imm,
                other => return self.fail(RuntimeError::TypeError(other)),
            };

            let result = i16::from(a_val) as i32 - i16::from(b) as i32;

            if result > i16::MAX.into() {
                self.set_flag(Flags::OF);
                self.set_reg(a, WordI::from((result % (i16::MAX as i32)) as i16).raw().into());
            } else if result < i16::MIN.into() {
                self.set_flag(Flags::OF);
                self.set_reg(a, WordI::from(-(-result % -(i16::MIN as i32)) as i16).raw().into());
            } else {
                self.set_reg(a, (a_val - b).raw().into());
            }
        } else {
            let a_val = self.get_reg(a);
            let b = match b {
                Value::Reg(reg) => self.get_reg(reg),
                Value::Addr(adr) => self.ram.get_word_unchecked(adr.into()).into(),
                Value::RegAddr(reg) => self.ram.get_word_unchecked(self.get_reg(reg).into()).into(),
                Value::Imm(imm) => imm,
                other => return self.fail(RuntimeError::TypeError(other)),
            };

            let result = u16::from(a_val) as u32 - u16::from(b) as u32;

            if result > u16::MAX.into() {
                self.set_flag(Flags::OF);
                self.set_reg(a, ((result % (u16::MAX as u32)) as u16).into());
            } else {
                self.set_reg(a, a_val - b);
            }
        }

        Pass
    }
    unsafe fn NEG(&mut self, Args1(a): Args1) -> Status {
        match a {
            Value::RegI(index) =>    {
                self.set_reg(index, (-WordI::from(self.get_reg_signed(index))).raw().into());
            }
            other => return self.fail(RuntimeError::TypeError(other)),
        }

        Pass
    }
    unsafe fn CALL(&mut self, Args1(a): Args1) -> Status {
        let called_from = self.get_reg(IP);
        let ip = match a {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Imm(imm) => imm,
            Value::Addr(addr) => self.ram.get_word_unchecked(addr.into()).into(),
            Value::RegAddr(reg) => self.ram.get_word_unchecked(self.get_reg(reg).into()).into(),
            other => return self.fail(RuntimeError::TypeError(other)),
        };
        self.set_reg(IP, ip);

        let sp = self.ram.get_word_unchecked(0xCFFE);
        unsafe { self.ram.store_word_unchecked(0xCFFE, (sp+2).into()); } // Increment stack pointer
        unsafe { self.ram.store_word_unchecked(0xC000+sp, called_from); }

        Pass
    }
    unsafe fn RET(&mut self, _: Args0) -> Status {
        let sp = self.ram.get_word_unchecked(0xCFFE);
        let return_to = self.ram.get_word_unchecked(0xC000+sp-2);
        unsafe { self.ram.store_word_unchecked(0xCFFE, (sp-2).into()); } // Decrement stack pointer

        self.set_reg(IP, return_to.into());

        Pass
    }

    /// Reads a single byte from the program ROM and advances the ip
    fn read_program_rom(&mut self) -> Result<u8, RuntimeError> {
        if self.ip.get() >= 0x4000 { Err(RuntimeError::InstructionOverflow)? }
        let addr = (self.ip + 0xD000).into();
        let out = self.ram.get(addr)?;
        self.ip += 1;
        Ok(out)
    }

    /// Reads a full call from the program ROM
    fn read_instruction(&mut self) -> Result<InstructionCall, RuntimeError> {
        let instruction = IS::try_from(self.read_program_rom()?)?;

        let types = self.read_program_rom()?;
        let operand1 = match types & 0b11110000 {
            0b0000_0000 => Arg::None,
            0b0001_0000 => Arg::Reg(self.read_program_rom()?),
            0b0010_0000 => Arg::Addr(WordU::new(self.read_program_rom()?, self.read_program_rom()?)),
            0b0011_0000 => Arg::Imm(WordU::new(self.read_program_rom()?, self.read_program_rom()?)),
            0b0100_0000 => Arg::RegAddr(self.read_program_rom()?),
            0b0101_0000 => Arg::RegI(self.read_program_rom()?),
            0b0110_0000 => Arg::ImmI(WordI::new(self.read_program_rom()?, self.read_program_rom()?)),
            _ => Err(RuntimeError::MalformedTypeByte(types))?,
        };
        let operand2 = match types & 0b00001111 {
            0b0000_0000 => Arg::None,
            0b0000_0001 => Arg::Reg(self.read_program_rom()?),
            0b0000_0010 => Arg::Addr(WordU::new(self.read_program_rom()?, self.read_program_rom()?)),
            0b0000_0011 => Arg::Imm(WordU::new(self.read_program_rom()?, self.read_program_rom()?)),
            0b0000_0100 => Arg::RegAddr(self.read_program_rom()?),
            0b0000_0101 => Arg::RegI(self.read_program_rom()?),
            0b0000_0110 => Arg::ImmI(WordI::new(self.read_program_rom()?, self.read_program_rom()?)),
            _ => Err(RuntimeError::MalformedTypeByte(types))?,
        };
        let call = InstructionCall {
            instruction,
            args: crate::proc::_Args::try_new(operand1, operand2).or(Err(RuntimeError::MalformedTypeByte(types)))?,
        };

        unsafe {
            let arg1 = match operand1 {
                Arg::Reg(index) => Some(&self.get_reg(index).to_string()),
                Arg::RegI(index) => Some(&self.get_reg_signed(index).to_string()),
                Arg::Addr(word) => Some(&self.ram.get_word_unchecked(word.into()).to_string()),
                Arg::RegAddr(index) => Some(&self.ram.get_word_unchecked(self.get_reg(index).into()).to_string()),
                _ => None,
            };
            let arg1 = if arg1.is_some() { format!("{operand1}={}, ", arg1.unwrap()) } else { String::new() };
            
            let arg2 = match operand2 {
                Arg::Reg(index) => Some(&self.get_reg(index).to_string()),
                Arg::RegI(index) => Some(&self.get_reg_signed(index).to_string()),
                Arg::Addr(word) => Some(&self.ram.get_word_unchecked(word.into()).to_string()),
                Arg::RegAddr(index) => Some(&self.ram.get_word_unchecked(self.get_reg(index).into()).to_string()),
                _ => None,
            };
            let arg2 = if arg2.is_some() { format!("{operand2}={}, ", arg2.unwrap()) } else { String::new() };
            
            if log::max_level() >= log::Level::Debug {
                debug!("0x{:02X}: {call}{arg1}{arg2}", u16::from(self.ip)+0xD000);
            } else {
                let msg = info!("{call}");
                msg
            }
        }

        Ok(call)
    }

    fn run_call(&mut self, call: InstructionCall) -> Status {
        unsafe {
            match call.instruction {
                IS::CMP =>  self.CMP(call.args.try_into().unwrap()),
                IS::ADD =>  self.ADD(call.args.try_into().unwrap()),
                IS::DEC =>  self.DEC(call.args.try_into().unwrap()),
                // IS::DIV =>  self.DIV(call.args.try_into().unwrap()),
                IS::HLT =>  self.HLT(call.args.try_into().unwrap()),
                IS::INC =>  self.INC(call.args.try_into().unwrap()),
                // IS::INT =>  self.INT(call.args.try_into().unwrap()),
                IS::JMP =>  self.JMP(call.args.try_into().unwrap()),
                IS::JE =>   self.JE(call.args.try_into().unwrap()),
                IS::JNE =>  self.JNE(call.args.try_into().unwrap()),
                IS::JL =>   self.JL(call.args.try_into().unwrap()),
                IS::JG =>   self.JG(call.args.try_into().unwrap()),
                IS::JO =>   self.JO(call.args.try_into().unwrap()),
                IS::JZ =>   self.JZ(call.args.try_into().unwrap()),
                IS::MOV =>  self.MOV(call.args.try_into().unwrap()),
                // IS::MUL =>  self.MUL(call.args.try_into().unwrap()),
                IS::NOP =>  self.NOP(call.args.try_into().unwrap()),
                IS::POP =>  self.POP(call.args.try_into().unwrap()),
                IS::PUSH => self.PUSH(call.args.try_into().unwrap()),
                IS::REM =>  self.REM(call.args.try_into().unwrap()),
                IS::SUB =>  self.SUB(call.args.try_into().unwrap()),
                IS::NEG =>  self.NEG(call.args.try_into().unwrap()),
                IS::CALL => self.CALL(call.args.try_into().unwrap()),
                IS::RET =>  self.RET(call.args.try_into().unwrap()),
                IS::INT =>  self.INT(call.args.try_into().unwrap()),
            }
        }
    }

    /// Executes the CPU!
    pub fn run(&mut self) -> Result<(), Error> {
        // for _ in 0..500 {
        loop {
            let call = self.read_instruction()?;
            let status = self.run_call(call);

            match status {
                Pass => (),
                Halt => break,
                Fail(source, e) => return Err(Error::new(e, Some(source))),
                Intr(e) => return Err(Error::new(e, None)),
            }
        }

        Ok(())
    }
}
impl Default for Cpu {
    fn default() -> Self {
        Self {
            ram: Default::default(),
            ax: Register::new(0),
            bx: Register::new(1),
            cx: Register::new(2),
            dx: Register::new(3),
            sp: Register {index: 4, high: 0x80, low: 0x00},
            ip: Register::new(5),
            flags: Register::new(6),
            
            prog_len_: Vec::new(),
        }
    }
}
impl Display for Cpu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ram = format!("{}", self.ram)
            .split('\n')
            .map(|a| "    ".to_owned() + a)
            .collect::<Vec<_>>()
            .join("\n");
        let ram = ram.trim();

        write!(f, "\x1b[1m===BEGIN REGISTERS===\x1b[0m
    %ax: {:X}
    %bx: {:X}
    %cx: {:X}
    %dx: {:X}
    %sp: {}
    %ip: {}
    %flags: {:b}
\x1b[1m===END REGISTERS===\x1b[0m

\x1b[1m===START RAM===\x1b[0m
    {ram}
\x1b[1m===END RAM===\x1b[0m",
        self.ax,self.bx,self.cx,self.dx,self.sp,self.ip,self.flags)
    }
}