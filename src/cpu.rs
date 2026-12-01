use crate::error::RuntimeError;
use crate::{memory::{Flags, Ram, Register}, proc::{Args, Instruction, InstructionCall}};

use std::fmt::Display;

/// Contains the types that instructions can take
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A register
    Reg(u8),
    /// An address in memory
    Adr(u16),
    /// A direct value
    Imm(u16),
    /// An id for a label in the code
    Lbl(u8),
}
impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Reg(val) => match val {
                0 => write!(f, "%ax"),
                1 => write!(f, "%bx"),
                2 => write!(f, "%cx"),
                3 => write!(f, "%dx"),
                4 => write!(f, "%sp"),
                5 => write!(f, "%ip"),
                6 => write!(f, "%flags"),
                _ => panic!("Invalid register")
            },
            Value::Adr(val) => write!(f, "$0x{:02X}", val),
            Value::Imm(val) => write!(f, "{}", val),
            Value::Lbl(val) => write!(f, "_{}", val),
        }
    }
}

#[derive(Debug)]
pub struct Value16 {
    pub high: u8,
    pub low: u8,
}
impl From<u16> for Value16 {
    fn from(value: u16) -> Self {
        Self {
            high: ((value & 0xFF00) >> 8) as u8,
            low: (value & 0x00FF) as u8,
        }
    }
}
impl Into<u16> for Value16 {
    fn into(self) -> u16 {
        ((self.high as u16) << 8) + self.low as u16
    }
}
impl From<Register> for Value16 {
    fn from(value: Register) -> Self {
        Self {
            high: ((u16::from(value) & 0xFF00) >> 8) as u8,
            low: (u16::from(value) & 0x00FF) as u8,
        }
    }
}
impl From<&Value> for Value16 {
    fn from(value: &Value) -> Self {
        match value {
            Value::Lbl(val)  |
            Value::Reg(val) => Self {
                high: *val,
                low: 0x00,
            },
            Value::Adr(val)  |
            Value::Imm(val) => Self {
                high: ((val & 0xFF00) >> 8) as u8,
                low: (val & 0x00FF) as u8,
            },
        }
    }
}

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
    pub flag: Register,
}
#[allow(non_snake_case)]
#[allow(unused)]
impl Cpu {
    /// Gets the CPU's nth register
    /// ## Example
    /// ```
    /// let cpu = computer::cpu::Cpu::default();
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
            6 => Box::new(self.flag),
            _ => panic!(),
        }
    }

    pub fn ADC(&mut self, args: Args) {
        let a = args.0.expect("Wrong number of arguments");
    }
    pub fn ADD(&mut self, args: Args) {
        let a = args.0.expect("Wrong number of arguments");

        let a = match a {
            Value::Reg(reg) => u16::from(*self.get_reg(reg)),
            Value::Adr(adr) => self.ram.get_word(adr),
            Value::Imm(imm) => imm,
            _ => panic!("Type error"),
        } as u32;
        let r = u16::from(self.ax) as u32;

        self.ax = if a+r > u16::MAX.into() {
            self.flag = self.flag | Flags::OF;
            (((a+r) % u16::MAX as u32) as u16).into()
        } else {
            ((a+r) as u16).into()
        }
    }
    pub fn AND(&mut self, args: Args) {
        let a = args.0.expect("Wrong number of arguments");
    }
    // pub fn CMP(&mut self, args: Args) {todo!()}
    pub fn DEC(&mut self, args: Args) {
        self.ax = (u16::from(self.ax) - 1).into();
    }
    pub fn DIV(&mut self, args: Args) {
        let a = args.0.expect("Wrong number of arguments");

        let a = match a {
            Value::Reg(reg) => u16::from(*self.get_reg(reg)),
            Value::Adr(adr) => self.ram.get_word(adr),
            Value::Imm(imm) => imm,
            _ => panic!("Type error"),
        } as u32;
        let r = u16::from(self.ax) as u32;

        self.ax = if a/r > u16::MAX.into() {
            self.flag = self.flag | Flags::OF;
            (((a/r) % u16::MAX as u32) as u16).into()
        } else {
            ((a/r) as u16).into()
        }
    }
    pub fn HLT(&mut self, args: Args) {
    }
    pub fn INC(&mut self, args: Args) {
        self.ax = (u16::from(self.ax) + 1).into();
    }
    // pub fn INT(&mut self) {todo!()}
    pub fn JMP(&mut self, args: Args) {
        let a = args.0.expect("Wrong number of arguments");

        let ip = match a {
            Value::Reg(reg) => (*self.get_reg(reg)).clone().into(),
            Value::Imm(imm) => imm,
            _ => panic!("Type error"),
        };
        self.ip = Register::from(ip);
    }
    // TODO: JUMPS
    pub fn MOV(&mut self, args: Args) {
        let a = args.0.expect("Wrong number of arguments");
        let b = args.1.expect("Wrong number of arguments");

        match a {
            Value::Reg(mut regA) => {
                match b {
                    Value::Reg(regB) => *self.get_reg(regA) = *self.get_reg(regB),
                    Value::Adr(_) => panic!("Second argument to MOV cannot be an address in memory"),
                    Value::Imm(imm) => *self.get_reg(regA) = imm.into(),
                    _ => panic!("Type error"),
                }
            },
            Value::Adr(adr) => {
                match b {
                    Value::Reg(regB) => self.ram.store_word(adr, Value16::from(*self.get_reg(regB))),
                    Value::Adr(_) => panic!("Second argument to MOV cannot be an address in memory"),
                    Value::Imm(imm) => todo!(),
                    _ => panic!("Type error"),
                }
            },
            _ => panic!("Type error"),
        }
    }
    pub fn MUL(&mut self, args: Args) {
        let a = args.0.expect("Wrong number of arguments");

        let a = match a {
            Value::Reg(reg) => u16::from(*self.get_reg(reg)),
            Value::Adr(adr) => self.ram.get_word(adr),
            Value::Imm(imm) => imm,
            _ => panic!("Type error"),
        } as u32;
        let r = u16::from(self.ax) as u32;

        self.ax = if a*r > u16::MAX.into() {
            self.flag = self.flag | Flags::OF;
            (((a*r) % u16::MAX as u32) as u16).into()
        } else {
            ((a*r) as u16).into()
        }
    }
    // pub fn NEG(&mut self) {todo!()}
    pub fn NOP(&mut self, args: Args) {
    }
    pub fn NOT(&mut self, args: Args) {
        let a = args.0.expect("Wrong number of arguments");
    }
    pub fn OR(&mut self, args: Args) {
        let a = args.0.expect("Wrong number of arguments");
    }
    pub fn POP(&mut self, args: Args) {
    }
    pub fn PUSH(&mut self, args: Args) {
        let a = args.0.expect("Wrong number of arguments");
    }
    pub fn RCR(&mut self, args: Args) {
    }
    pub fn RCL(&mut self, args: Args) {
    }
    pub fn ROR(&mut self, args: Args) {
    }
    pub fn ROL(&mut self, args: Args) {
    }
    pub fn SUB(&mut self, args: Args) {
        let a = args.0.expect("Wrong number of arguments");

        // this may not work i literally just swapped + to - and it might've broken things
        let a = match a {
            Value::Reg(reg) => u16::from(*self.get_reg(reg)),
            Value::Adr(adr) => self.ram.get_word(adr),
            Value::Imm(imm) => imm,
            _ => panic!("Type error"),
        } as u32;
        let r = u16::from(self.ax) as u32;

        self.ax = if a-r > u16::MAX.into() {
            self.flag = self.flag | Flags::OF;
            (((a-r) % u16::MAX as u32) as u16).into()
        } else {
            ((a-r) as u16).into()
        }
    }
    pub fn XOR(&mut self, args: Args) {
        let a = args.0.expect("Wrong number of arguments");
    }

    fn read_program_rom(&mut self) -> u8 {
        let out = self.ram.get(u16::from(self.ip) + 0xC000);
        self.ip += 1;
        out
    }

    fn read_instruction(&mut self) -> Result<InstructionCall, RuntimeError> {
        let instruction = Instruction::try_from(self.read_program_rom())?;
        let types = self.read_program_rom();
        let operand1 = match types & 0b1100 {
            0b0000 => None,
            0b0100 => Some(Value::Reg(self.read_program_rom())),
            0b1000 => Some(Value::Adr(Value16 { low: self.read_program_rom(), high: self.read_program_rom() }.into())),
            0b1100 => Some(Value::Imm(Value16 { low: self.read_program_rom(), high: self.read_program_rom() }.into())),
            _ => Err(RuntimeError::MalformedTypeByte(types))?,
        };
        let operand2 = match types & 0b0011 {
            0b0000 => None,
            0b0001 => Some(Value::Reg(self.read_program_rom())),
            0b0010 => Some(Value::Adr(Value16 { low: self.read_program_rom(), high: self.read_program_rom() }.into())),
            0b0011 => Some(Value::Imm(Value16 { low: self.read_program_rom(), high: self.read_program_rom() }.into())),
            _ => Err(RuntimeError::MalformedTypeByte(types))?,
        };
        let call = InstructionCall {
            instruction,
            args: Args(operand1, operand2),
        };
        
        #[cfg(debug_assertions)] println!("0x{:02X}: {call}", u16::from(self.ip)+0xC000);

        Ok(call)
    }

    pub fn run(&mut self) -> Result<(), RuntimeError> {
        loop {
            self.read_instruction()?.run(self)
        }
    }
}
impl Default for Cpu {
    fn default() -> Self {
        Self {
            ram: Ram::default(),
            ax: Register {
                index: 0,
                ..Register::default()
            },
            bx: Register {
                index: 1,
                ..Register::default()
            },
            cx: Register {
                index: 2,
                ..Register::default()
            },
            dx: Register {
                index: 3,
                ..Register::default()
            },
            sp: Register {
                index: 4,
                ..Register::default()
            },
            ip: Register {
                index: 5,
                ..Register::default()
            },
            flag: Register {
                index: 6,
                ..Register::default()
            },
        }
    }
}