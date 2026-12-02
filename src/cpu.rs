use std::fmt::Display;

use crate::internal_prelude::*;
use crate::{memory::{Flags, Ram, Register}, proc::{Instruction, InstructionCall}};

/// CPU state container
pub struct Cpu {
    /// Cpu's RAM
    pub ram: Ram,

    /// Accumulator register (result of ALU)
    pub ax: Register,
    /// General purpose register X
    pub bx: Register,
    /// General purpose register Y
    pub cx: Register,
    /// General purpose register Z
    pub dx: Register,
    /// Stack pointer register
    pub sp: Register,
    /// Instruction pointer register
    pub ip: Register,
    /// Program state
    pub flags: Register,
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
    pub fn get_reg(&self, index: u8) -> Box<Register> {
        match index {
            0 => Box::new(self.ax),
            1 => Box::new(self.bx),
            2 => Box::new(self.cx),
            3 => Box::new(self.dx),
            4 => Box::new(self.sp),
            5 => Box::new(self.ip),
            6 => Box::new(self.flags),
            _ => panic!(),
        }
    }

    pub fn ADD(&mut self, Args2(a,b): Args2) {
        let mut a = match a {
            Value::Reg(index) => self.get_reg(index),
            _ => panic!("Type error"),
        };
        let b = match b {
            Value::Reg(reg) => u16::from(*self.get_reg(reg)),
            Value::Adr(adr) => self.ram.get_word(adr.into()),
            Value::Imm(imm) => imm.into(),
        } as u32;
        let r = u16::from(*a) as u32;

        a.set((if b+r > u16::MAX.into() {
            self.flags = self.flags | Flags::OF;
            (b + r) % u16::MAX as u32
        } else {
            b + r
        } as u16).into())
    }
    // pub fn CMP(&mut self, args: Args) {todo!()}
    pub fn DEC(&mut self, Args1(a): Args1) {
        let mut a = match a {
            Value::Reg(index) => self.get_reg(index),
            _ => panic!("Type error"),
        };
        a.set(a.get() - 1);
    }
    pub fn DIV(&mut self, Args2(a,b): Args2) {
        let mut a = match a {
            Value::Reg(index) => self.get_reg(index),
            _ => panic!("Type error"),
        };
        let b = match b {
            Value::Reg(reg) => u16::from(*self.get_reg(reg)),
            Value::Adr(adr) => self.ram.get_word(adr.into()),
            Value::Imm(imm) => imm.into(),
        } as u32;
        let r = u16::from(*a) as u32;

        a.set((if b/r > u16::MAX.into() {
            self.flags = self.flags | Flags::OF;
            (b / r) % u16::MAX as u32
        } else {
            b / r
        } as u16).into())
    }
    pub fn HLT(&mut self, args: Args0) {
    }
    pub fn INC(&mut self, Args1(a): Args1) {
        let mut a = match a {
            Value::Reg(index) => self.get_reg(index),
            _ => panic!("Type error"),
        };
        a.set(a.get() + 1);
    }
    pub fn INT(&mut self, Args1(a): Args1) {
        let a = match a {
            Value::Imm(word) => word,
            _ => panic!("Type error"),
        };
        todo!()
    }
    pub fn JMP(&mut self, Args1(a): Args1) {
        let ip = match a {
            Value::Reg(reg) => (*self.get_reg(reg)).clone().get(),
            Value::Imm(imm) => imm,
            _ => panic!("Type error"),
        };
        self.ip.set(ip);
    }
    // TODO: JUMPS
    pub fn MOV(&mut self, Args2(a, b): Args2) {
        match a {
            Value::Reg(regA) => {
                match b {
                    Value::Reg(regB) => self.get_reg(regA).set(self.get_reg(regB).get()),
                    Value::Imm(imm) => self.get_reg(regA).set(imm.into()),
                    _ => panic!("Type error"),
                }
            },
            Value::Adr(adr) => {
                match b {
                    Value::Reg(regB) => self.ram.store_word(adr.into(), (self.get_reg(regB).get()).into()),
                    Value::Imm(imm) => self.ram.store_word(adr.into(), imm.into()),
                    _ => panic!("Type error"),
                }
            },
            _ => panic!("Type error"),
        }
    }
    pub fn MUL(&mut self, Args2(a,b): Args2) {
        let mut a = match a {
            Value::Reg(index) => self.get_reg(index),
            _ => panic!("Type error"),
        };
        let b = match b {
            Value::Reg(reg) => u16::from(*self.get_reg(reg)),
            Value::Adr(adr) => self.ram.get_word(adr.into()),
            Value::Imm(imm) => imm.into(),
        } as u32;
        let r = u16::from(*a) as u32;

        a.set((if b*r > u16::MAX.into() {
            self.flags = self.flags | Flags::OF;
            (b * r) % u16::MAX as u32
        } else {
            b * r
        } as u16).into())
    }
    // pub fn NEG(&mut self) {todo!()}
    pub fn NOP(&mut self, args: Args0) {
    }
    pub fn POP(&mut self, Args1(a): Args1) {
        let val = self.ram.get_word(self.sp.into()).into();
        match a {
            Value::Reg(index)  => self.get_reg(index).set(val),
            Value::Adr(word) => self.ram.store_word(word.into(), val),
            _ => panic!("Type error"),
        }
    }
    pub fn PUSH(&mut self, Args1(a): Args1) {
        let a = match a {
            Value::Reg(index)  => self.get_reg(index).get(),
            Value::Adr(word) => self.ram.get_word(word.into()).into(),
            Value::Imm(word) => word.into(),
        };
        self.ram.store_word((self.sp.get() + 0x8000).into(), a);
        self.sp += 2;
    }
    pub fn SUB(&mut self, Args2(a,b): Args2) {
        let mut a = match a {
            Value::Reg(index) => self.get_reg(index),
            _ => panic!("Type error"),
        };
        let b = match b {
            Value::Reg(reg) => u16::from(*self.get_reg(reg)),
            Value::Adr(adr) => self.ram.get_word(adr.into()),
            Value::Imm(imm) => imm.into(),
        } as u32;
        let r = u16::from(*a) as u32;

        a.set((if b-r > u16::MAX.into() {
            self.flags = self.flags | Flags::OF;
            (b - r) % u16::MAX as u32
        } else {
            b - r
        } as u16).into())
    }

    /// Reads a single byte from the program ROM and advances the ip
    fn read_program_rom(&mut self) -> u8 {
        let out = self.ram.get(u16::from(self.ip) + 0xC000);
        self.ip += 1;
        out
    }

    /// Reads a full call from the program ROM
    fn read_instruction(&mut self) -> Result<InstructionCall, RuntimeError> {
        let instruction = Instruction::try_from(self.read_program_rom())?;
        let types = self.read_program_rom();
        let operand1 = match types & 0b1100 {
            0b0000 => Arg::None,
            0b0100 => Arg::Reg(self.read_program_rom()),
            0b1000 => Arg::Adr(Word::new(self.read_program_rom(), self.read_program_rom())),
            0b1100 => Arg::Imm(Word::new(self.read_program_rom(), self.read_program_rom())),
            _ => Err(RuntimeError::MalformedTypeByte(types))?,
        };
        let operand2 = match types & 0b0011 {
            0b0000 => Arg::None,
            0b0001 => Arg::Reg(self.read_program_rom()),
            0b0010 => Arg::Adr(Word::new(self.read_program_rom(), self.read_program_rom())),
            0b0011 => Arg::Imm(Word::new(self.read_program_rom(), self.read_program_rom())),
            _ => Err(RuntimeError::MalformedTypeByte(types))?,
        };
        let call = InstructionCall {
            instruction,
            args: crate::proc::_Args::try_new(operand1, operand2).or(Err(RuntimeError::MalformedTypeByte(types)))?,
        };
        
        // #[cfg(debug_assertions)] println!("0x{:02X}: {call}", u16::from(self.ip)+0xC000);

        Ok(call)
    }

    /// Runs the cpu!!
    pub fn run(&mut self) -> Result<(), RuntimeError> {
        loop {
            println!("{self}");
            self.read_instruction()?.run(self)?
        }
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