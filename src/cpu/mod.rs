mod instructions;

use crate::internal_prelude::*;
// use crate::memory::Flags;
// use crate::{memory::{Ram, Register}, proc::{IS, InstructionCall}};
use std::fmt::Display;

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
        unsafe { self.ram.store_bytes_unchecked(0xE000, prog); }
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

    /// Reads a single byte from the program ROM and advances the ip
    fn read_rom_byte(&mut self) -> CpuResult<u8> {
        if self.ip.get() >= 0x1000 { Err(RuntimeError::InstructionOverflow)? }
        let addr = (self.ip + 0xE000).into();
        let out = self.ram.get(addr)?;
        self.ip += 1;
        Ok(out)
    }

    /// Reads a string from the program ROM and advances the ip, will keep reading until a \0 is encountered
    fn read_rom_string(&mut self) -> CpuResult<String> {
        let mut string = String::new();
        loop {
            let byte = self.read_rom_byte()?;
            dbg!(byte);
            string.push(byte.into());

            if byte == b'\0' { break }
        }

        Ok(string)
    }

    /// Reads a full call from the program ROM
    fn read_instruction(&mut self) -> CpuResult<InstructionCall> {
        let instruction = IS::try_from(self.read_rom_byte()?)?;

        let types = self.read_rom_byte()?;
        let operand1 = match types & 0b11110000 {
            0b0000_0000 => Arg::None,
            0b0001_0000 => Arg::Reg(self.read_rom_byte()?),
            0b0010_0000 => Arg::Addr(WordU::new(self.read_rom_byte()?, self.read_rom_byte()?)),
            0b0011_0000 => Arg::Imm(WordU::new(self.read_rom_byte()?, self.read_rom_byte()?)),
            0b0100_0000 => Arg::RegAddr(self.read_rom_byte()?),
            0b0101_0000 => Arg::RegI(self.read_rom_byte()?),
            0b0110_0000 => Arg::ImmI(WordI::new(self.read_rom_byte()?, self.read_rom_byte()?)),
            0b0000_0111 => Arg::String(self.read_rom_string()?),
            _ => Err(RuntimeError::MalformedTypeByte(types))?,
        };
        let operand2 = match types & 0b00001111 {
            0b0000_0000 => Arg::None,
            0b0000_0001 => Arg::Reg(self.read_rom_byte()?),
            0b0000_0010 => Arg::Addr(WordU::new(self.read_rom_byte()?, self.read_rom_byte()?)),
            0b0000_0011 => Arg::Imm(WordU::new(self.read_rom_byte()?, self.read_rom_byte()?)),
            0b0000_0100 => Arg::RegAddr(self.read_rom_byte()?),
            0b0000_0101 => Arg::RegI(self.read_rom_byte()?),
            0b0000_0110 => Arg::ImmI(WordI::new(self.read_rom_byte()?, self.read_rom_byte()?)),
            0b0111_0000 => Arg::String(self.read_rom_string()?),
            _ => Err(RuntimeError::MalformedTypeByte(types))?,
        };
        let call = InstructionCall {
            instruction,
            args: crate::proc::_Args::try_new(operand1.clone(), operand2.clone()).or(Err(RuntimeError::MalformedTypeByte(types)))?,
        };

        unsafe {
            let arg1 = match &operand1 {
                Arg::Reg(index) => Some(&self.get_reg(*index).to_string()),
                Arg::RegI(index) => Some(&self.get_reg_signed(*index).to_string()),
                Arg::Addr(word) => Some(&self.ram.get_word_unchecked(word.to_owned().into()).to_string()),
                Arg::RegAddr(index) => Some(&self.ram.get_word_unchecked(self.get_reg(*index).into()).to_string()),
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
                debug!("0x{:02X}: {call}{arg1}{arg2}", u16::from(self.ip)+0xE000);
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
                IS::CMP =>  instructions::CMP(self, call.args.try_into().unwrap()),
                IS::ADD =>  instructions::ADD(self, call.args.try_into().unwrap()),
                IS::DEC =>  instructions::DEC(self, call.args.try_into().unwrap()),
                // IS::DIV =>  self.DIV(call.args.try_into().unwrap()),
                IS::HLT =>  instructions::HLT(self, call.args.try_into().unwrap()),
                IS::INC =>  instructions::INC(self, call.args.try_into().unwrap()),
                IS::JMP =>  instructions::JMP(self, call.args.try_into().unwrap()),
                IS::JE =>   instructions::JE(self, call.args.try_into().unwrap()),
                IS::JNE =>  instructions::JNE(self, call.args.try_into().unwrap()),
                IS::JL =>   instructions::JL(self, call.args.try_into().unwrap()),
                IS::JG =>   instructions::JG(self, call.args.try_into().unwrap()),
                IS::JO =>   instructions::JO(self, call.args.try_into().unwrap()),
                IS::JZ =>   instructions::JZ(self, call.args.try_into().unwrap()),
                IS::MOV =>  instructions::MOV(self, call.args.try_into().unwrap()),
                // IS::MUL =>  self.MUL(call.args.try_into().unwrap()),
                IS::NOP =>  instructions::NOP(self, call.args.try_into().unwrap()),
                IS::POP =>  instructions::POP(self, call.args.try_into().unwrap()),
                IS::PUSH => instructions::PUSH(self, call.args.try_into().unwrap()),
                IS::REM =>  instructions::REM(self, call.args.try_into().unwrap()),
                IS::SUB =>  instructions::SUB(self, call.args.try_into().unwrap()),
                IS::NEG =>  instructions::NEG(self, call.args.try_into().unwrap()),
                IS::CALL => instructions::CALL(self, call.args.try_into().unwrap()),
                IS::RET =>  instructions::RET(self, call.args.try_into().unwrap()),
                IS::INT =>  instructions::INT(self, call.args.try_into().unwrap()),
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