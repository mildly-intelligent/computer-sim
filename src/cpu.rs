use std::fmt::Display;

use crate::internal_prelude::*;
use crate::memory::Flags;
use crate::{memory::{Ram, Register}, proc::{Instruction, InstructionCall}};

pub(crate) mod registers {
    pub const AX: u8 = 0;
    pub const BX: u8 = 1;
    pub const CX: u8 = 2;
    pub const DX: u8 = 3;
    pub const SP: u8 = 4;
    pub const IP: u8 = 5;
    pub const FLAGS: u8 = 6;
}
use registers::*;

#[derive(Debug)]
pub enum Status {
    Pass,
    Halt,
    Fail(RuntimeError),
}
use Status::*;
impl Status {
    pub fn result(self) -> Result<(), RuntimeError> {
        match self {
            Pass => Ok(()),
            Halt => Err(RuntimeError::Halt),
            Fail(e) => Err(e),
        }
    }
}
impl From<Result<(), RuntimeError>> for Status {
    fn from(value: Result<(), RuntimeError>) -> Self {
        if let Err(e) = value {
            match e {
                RuntimeError::Halt => Halt,
                e => Fail(e),
            }
        } else {
            Pass
        }
    }
}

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
}
#[allow(non_snake_case)]
#[allow(unused)]
impl Cpu {
    /// Gets the CPU's nth register
    /// ## Example
    /// ```
    /// use computer::cpu::Cpu;
    /// let cpu = Cpu::default();
    /// assert_eq!(*cpu.get_reg(2), cpu.cx);
    /// ```
    pub fn get_reg(&self, index: u8) -> Word {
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

    pub fn set_reg(&mut self, index: u8, word: Word) {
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
    }

    pub fn get_flag(&self, flag: Flags) -> bool { self.flags.get() & flag != 0 }
    pub fn set_flag(&mut self, flag: Flags) { self.set_reg(FLAGS, (self.get_reg(FLAGS) | flag)) }
    pub fn unset_flag(&mut self, flag: Flags) { self.set_reg(FLAGS, (self.get_reg(FLAGS) & !flag)) }

    pub fn ADD(&mut self, Args2(a,b): Args2) -> Status {
        let a = match a {
            Value::Reg(index) => index,
            _ => panic!("Type error"),
        };
        let a_val = self.get_reg(a);
        let b = match b {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Adr(adr) => self.ram.get_word(adr.into()).into(),
            Value::Imm(imm) => imm,
        };

        let result = u16::from(a_val) as u32 + u16::from(b) as u32;

        if result > u32::MAX {
            self.set_flag(Flags::OF);
            self.set_reg(a, ((result % u32::MAX) as u16).into());
        } else {
            self.set_reg(a, a_val + b);
        }

        Pass
    }
    pub fn CMP(&mut self, Args2(a, b): Args2) -> Status {
        let a = match a {
            Value::Reg(reg)  => self.get_reg(reg),
            Value::Adr(adr) => self.ram.get_word(adr.into()).into(),
            Value::Imm(imm) => imm,
        };
        let b = match b {
            Value::Reg(reg)  => self.get_reg(reg),
            Value::Adr(adr) => self.ram.get_word(adr.into()).into(),
            Value::Imm(imm) => imm,
        };

        if a == b { self.set_flag(Flags::EQ); }
        else if a > b { self.set_flag(Flags::GT); }
        else if a < b { self.set_flag(Flags::LT); }

        Pass
    }
    pub fn DEC(&mut self, Args1(a): Args1) -> Status {
        let a = match a {
            Value::Reg(index) => index,
            _ => panic!("Type error"),
        };
        self.set_reg(a, self.get_reg(a) - 1);

        Pass
    }
    pub fn DIV(&mut self, Args2(a,b): Args2) -> Status {
        let a = match a {
            Value::Reg(index) => index,
            _ => panic!("Type error"),
        };
        let a_val = self.get_reg(a);
        let b = match b {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Adr(adr) => self.ram.get_word(adr.into()).into(),
            Value::Imm(imm) => imm,
        };

        self.set_reg(a, a_val + b);

        Pass
    }
    pub fn HLT(&mut self, args: Args0) -> Status { Halt }
    pub fn INC(&mut self, Args1(a): Args1) -> Status {
        let a = match a {
            Value::Reg(index) => index,
            _ => panic!("Type error"),
        };
        self.set_reg(a, self.get_reg(a) + 1);

        Pass
    }
    pub fn INT(&mut self, Args1(a): Args1) -> Status {
        let a = match a {
            Value::Imm(value) => value,
            _ => panic!("Type error"),
        };

        Pass
    }
    pub fn JMP(&mut self, Args1(a): Args1) -> Status {
        let ip = match a {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Imm(imm) => imm,
            _ => panic!("Type error"),
        };
        self.set_reg(IP, ip);

        Pass
    }
    pub fn JEQ(&mut self, Args1(a): Args1) -> Status {
        if !self.get_flag(Flags::EQ) { return Pass }

        let ip = match a {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Imm(imm) => imm,
            _ => panic!("Type error"),
        };
        self.set_reg(IP, ip);

        Pass
    }
    pub fn JG(&mut self, Args1(a): Args1) -> Status {
        if !self.get_flag(Flags::GT) { return Pass }

        let ip = match a {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Imm(imm) => imm,
            _ => panic!("Type error"),
        };
        self.set_reg(IP, ip);

        Pass
    }
    pub fn JL(&mut self, Args1(a): Args1) -> Status {
        if !self.get_flag(Flags::LT) { return Pass }

        let ip = match a {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Imm(imm) => imm,
            _ => panic!("Type error"),
        };
        self.set_reg(IP, ip);

        Pass
    }
    pub fn JO(&mut self, Args1(a): Args1) -> Status {
        if !self.get_flag(Flags::OF) { return Pass }

        let ip = match a {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Imm(imm) => imm,
            _ => panic!("Type error"),
        };
        self.set_reg(IP, ip);

        Pass
    }
    pub fn MOV(&mut self, Args2(a, b): Args2) -> Status {
        match a {
            Value::Reg(regA) => {
                match b {
                    Value::Reg(regB) => self.set_reg(regA, self.get_reg(regB)),
                    Value::Imm(imm) => self.set_reg(regA, imm.into()),
                    _ => panic!("Type error"),
                }
            },
            Value::Adr(adr) => {
                match b {
                    Value::Reg(regB) => self.ram.store_word(adr.into(), self.get_reg(regB).into()),
                    Value::Imm(imm) => self.ram.store_word(adr.into(), imm.into()),
                    _ => panic!("Type error"),
                }
            },
            _ => panic!("Type error"),
        }

        Pass
    }
    pub fn MUL(&mut self, Args2(a,b): Args2) -> Status {
        let a = match a {
            Value::Reg(index) => index,
            _ => panic!("Type error"),
        };
        let a_val = self.get_reg(a);
        let b = match b {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Adr(adr) => self.ram.get_word(adr.into()).into(),
            Value::Imm(imm) => imm,
        };

        self.set_reg(a, a_val + b);
        
        Pass
    }
    // pub fn NEG(&mut self) {todo!()}
    pub fn NOP(&mut self, args: Args0) -> Status { Pass }
    pub fn POP(&mut self, Args1(a): Args1) -> Status {
        let val = self.ram.get_word(self.sp.into()).into();
        match a {
            Value::Reg(index)  => self.set_reg(index, val),
            Value::Adr(addr) => self.ram.store_word(addr.into(), val),
            _ => panic!("Type error"),
        }

        Pass
    }
    pub fn PUSH(&mut self, Args1(a): Args1) -> Status {
        let a = match a {
            Value::Reg(index)  => self.get_reg(index),
            Value::Adr(addr) => self.ram.get_word(addr.into()).into(),
            Value::Imm(value) => value,
        };
        if self.sp.get() >= 0x4000 { return Fail(RuntimeError::StackOverflow) }
        self.ram.store_word((self.get_reg(SP) + 0x8000).into(), a);
        self.sp += 2;

        Pass
    }
    pub fn SUB(&mut self, Args2(a,b): Args2) -> Status {
        let a = match a {
            Value::Reg(index) => index,
            _ => panic!("Type error"),
        };
        let a_val = self.get_reg(a);
        let b = match b {
            Value::Reg(reg) => self.get_reg(reg),
            Value::Adr(adr) => self.ram.get_word(adr.into()).into(),
            Value::Imm(imm) => imm
        };

        self.set_reg(a, a_val + b);

        Pass
    }

    /// Reads a single byte from the program ROM and advances the ip
    fn read_program_rom(&mut self) -> Result<u8, RuntimeError> {
        if self.ip.get() >= 0x4000 { Err(RuntimeError::InstructionOverflow)? }
        let addr = (self.ip + 0xC000).into();
        let out = self.ram.get(addr);
        self.ip += 1;
        Ok(out)
    }

    /// Reads a full call from the program ROM
    fn read_instruction(&mut self) -> Result<InstructionCall, RuntimeError> {
        let instruction = Instruction::try_from(self.read_program_rom()?)?;

        let types = self.read_program_rom()?;
        let operand1 = match types & 0b1100 {
            0b0000 => Arg::None,
            0b0100 => Arg::Reg(self.read_program_rom()?),
            0b1000 => Arg::Adr(Word::new(self.read_program_rom()?, self.read_program_rom()?)),
            0b1100 => Arg::Imm(Word::new(self.read_program_rom()?, self.read_program_rom()?)),
            _ => Err(RuntimeError::MalformedTypeByte(types))?,
        };
        let operand2 = match types & 0b0011 {
            0b0000 => Arg::None,
            0b0001 => Arg::Reg(self.read_program_rom()?),
            0b0010 => Arg::Adr(Word::new(self.read_program_rom()?, self.read_program_rom()?)),
            0b0011 => Arg::Imm(Word::new(self.read_program_rom()?, self.read_program_rom()?)),
            _ => Err(RuntimeError::MalformedTypeByte(types))?,
        };
        let call = InstructionCall {
            instruction,
            args: crate::proc::_Args::try_new(operand1, operand2).or(Err(RuntimeError::MalformedTypeByte(types)))?,
        };
        
        #[cfg(debug_assertions)] println!("0x{:02X}: {call}", u16::from(self.ip)+0xC000);

        Ok(call)
    }

    /// Runs the cpu!!
    pub fn run(&mut self) -> Result<(), RuntimeError> {
        for i in 0..200 {
            // #[cfg(debug_assertions)] println!("{self}");
            let status = self.read_instruction()?.run(self).into();
            if matches!(status, Halt) { break }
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
            sp: Register::new(4),
            ip: Register::new(5),
            flags: Register::new(6),
        }
    }
}
impl Display for Cpu {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "%ax: {}\n%bx: {}\n%cx: {}\n%dx: {}\n%sp: {}\n%ip: {}\n%flags: {}\nRAM: {}", self.ax,self.bx,self.cx,self.dx,self.sp,self.ip,self.flags, self.ram)
    }
}