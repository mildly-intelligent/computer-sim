#![allow(unsafe_op_in_unsafe_fn)]
#![allow(non_snake_case)]

use crate::internal_prelude::*;

pub unsafe fn ADD(cpu: &mut Cpu, Args2(a,b): Args2) -> Status {
    let (a, signed) = match a {
        Value::Reg(index) => (index, false),
        Value::RegI(index) => (index, true),
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };
    if signed {
        let a_val = WordI::from_raw(cpu.get_reg(a));
        let b = match b {
            Value::RegI(reg) => cpu.get_reg_signed(reg),
            Value::Addr(adr) => cpu.ram.get_word_unchecked(adr.into()).into(),
            Value::RegAddr(reg) => cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(),
            Value::ImmI(imm) => imm,
            other => return cpu.fail(RuntimeError::TypeError(other)),
        };

        let result = i16::from(a_val) as i32 + i16::from(b) as i32;

        if result > i16::MAX.into() {
            cpu.set_flag(Flags::OF);
            cpu.set_reg(a, WordI::from((result % (i16::MAX as i32)) as i16).raw().into());
        } else if result < i16::MIN.into() {
            cpu.set_flag(Flags::OF);
            cpu.set_reg(a, WordI::from(-(-result % -(i16::MIN as i32)) as i16).raw().into());
        } else {
            cpu.set_reg(a, (a_val + b).raw().into());
        }
    } else {
        let a_val = cpu.get_reg(a);
        let b = match b {
            Value::Reg(reg) => cpu.get_reg(reg),
            Value::Addr(adr) => cpu.ram.get_word_unchecked(adr.into()).into(),
            Value::RegAddr(reg) => cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(),
            Value::Imm(imm) => imm,
            other => return cpu.fail(RuntimeError::TypeError(other)),
        };

        let result = u16::from(a_val) as u32 + u16::from(b) as u32;

        if result > u16::MAX.into() {
            cpu.set_flag(Flags::OF);
            cpu.set_reg(a, ((result % (u16::MAX as u32)) as u16).into());
        } else {
            cpu.set_reg(a, a_val + b);
        }
    }

    Pass
}
pub unsafe fn CMP(cpu: &mut Cpu, Args2(a, b): Args2) -> Status {
    let (a, signed) = match a {
        Value::Reg(reg)  => (cpu.get_reg(reg), false),
        Value::Addr(adr) => (cpu.ram.get_word_unchecked(adr.into()).into(), false),
        Value::RegAddr(reg) => (cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(), false),
        Value::Imm(imm) => (imm, false),
        Value::RegI(index) => (cpu.get_reg(index), true),
        Value::ImmI(imm) => (imm.raw().into(), true),
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };
    let (a, b) = if signed {
        let b = match b {
            Value::RegI(reg)  => cpu.get_reg_signed(reg),
            Value::Addr(adr) => cpu.ram.get_word_unchecked(adr.into()).into(),
            Value::RegAddr(reg) => cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(),
            Value::ImmI(imm) => imm,
            other => return cpu.fail(RuntimeError::TypeError(other)),
        };
        (i16::from(WordI::from_raw(a)) as i32, i16::from(b) as i32)
    } else {
        let b = match b {
            Value::Reg(reg)  => cpu.get_reg(reg),
            Value::Addr(adr) => cpu.ram.get_word_unchecked(adr.into()).into(),
            Value::RegAddr(reg) => cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(),
            Value::Imm(imm) => imm,
            other => return cpu.fail(RuntimeError::TypeError(other)),
        };
        (u16::from(a) as i32, u16::from(b) as i32)
    };

    if a == b { cpu.set_flag(Flags::EQ); }
    else if a > b { cpu.set_flag(Flags::GT); }
    else if a < b { cpu.set_flag(Flags::LT); }

    Pass
}
pub unsafe fn DEC(cpu: &mut Cpu, Args1(a): Args1) -> Status {
    let a = match a {
        Value::Reg(index) => index,
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };
    cpu.set_reg(a, cpu.get_reg(a) - 1);

    Pass
}
pub unsafe fn HLT(_cpu: &mut Cpu, _: Args0) -> Status { Halt }
pub unsafe fn INC(cpu: &mut Cpu, Args1(a): Args1) -> Status {
    let a = match a {
        Value::Reg(index) => index,
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };
    cpu.set_reg(a, cpu.get_reg(a) + 1);

    Pass
}
pub unsafe fn INT(cpu: &mut Cpu, Args1(a): Args1) -> Status {
    let a: u16 = match a {
        Value::Imm(value) => value.into(),
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };

    Interrupt::try_from(a as u8)
        .and_then(|a| Ok(a.call(cpu)))
        .unwrap_or_else(|a| cpu.fail(a))
}
pub unsafe fn JMP(cpu: &mut Cpu, Args1(a): Args1) -> Status {
    let ip = match a {
        Value::Reg(reg) => cpu.get_reg(reg),
        Value::Imm(imm) => imm,
        Value::Addr(addr) => cpu.ram.get_word_unchecked(addr.into()).into(),
        Value::RegAddr(reg) => cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(),
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };
    cpu.set_reg(IP, ip);

    Pass
}
pub unsafe fn JE(cpu: &mut Cpu, Args1(a): Args1) -> Status {
    if !cpu.get_flag(Flags::EQ) { return Pass }
    cpu.unset_flag(Flags::EQ);
    

    let ip = match a {
        Value::Reg(reg) => cpu.get_reg(reg),
        Value::Imm(imm) => imm,
        Value::Addr(addr) => cpu.ram.get_word_unchecked(addr.into()).into(),
        Value::RegAddr(reg) => cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(),
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };
    cpu.set_reg(IP, ip);

    Pass
}
pub unsafe fn JNE(cpu: &mut Cpu, Args1(a): Args1) -> Status {
    if cpu.get_flag(Flags::EQ) { return Pass }
    cpu.unset_flag(Flags::EQ);
    

    let ip = match a {
        Value::Reg(reg) => cpu.get_reg(reg),
        Value::Imm(imm) => imm,
        Value::Addr(addr) => cpu.ram.get_word_unchecked(addr.into()).into(),
        Value::RegAddr(reg) => cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(),
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };
    cpu.set_reg(IP, ip);

    Pass
}
pub unsafe fn JG(cpu: &mut Cpu, Args1(a): Args1) -> Status {
    if !cpu.get_flag(Flags::GT) { return Pass }
    cpu.unset_flag(Flags::GT);

    let ip = match a {
        Value::Reg(reg) => cpu.get_reg(reg),
        Value::Imm(imm) => imm,
        Value::Addr(addr) => cpu.ram.get_word_unchecked(addr.into()).into(),
        Value::RegAddr(reg) => cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(),
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };
    cpu.set_reg(IP, ip);

    Pass
}
pub unsafe fn JL(cpu: &mut Cpu, Args1(a): Args1) -> Status {
    if !cpu.get_flag(Flags::LT) { return Pass }
    cpu.unset_flag(Flags::LT);

    let ip = match a {
        Value::Reg(reg) => cpu.get_reg(reg),
        Value::Imm(imm) => imm,
        Value::Addr(addr) => cpu.ram.get_word_unchecked(addr.into()).into(),
        Value::RegAddr(reg) => cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(),
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };
    cpu.set_reg(IP, ip);

    Pass
}
pub unsafe fn JO(cpu: &mut Cpu, Args1(a): Args1) -> Status {
    if !cpu.get_flag(Flags::OF) { return Pass }
    cpu.unset_flag(Flags::OF);

    let ip = match a {
        Value::Reg(reg) => cpu.get_reg(reg),
        Value::Imm(imm) => imm,
        Value::Addr(addr) => cpu.ram.get_word_unchecked(addr.into()).into(),
        Value::RegAddr(reg) => cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(),
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };
    cpu.set_reg(IP, ip);

    Pass
}
pub unsafe fn JZ(cpu: &mut Cpu, Args1(a): Args1) -> Status {
    if !cpu.get_flag(Flags::ZF) { return Pass }
    cpu.unset_flag(Flags::ZF);

    let ip = match a {
        Value::Reg(reg) => cpu.get_reg(reg),
        Value::Imm(imm) => imm,
        Value::Addr(addr) => cpu.ram.get_word_unchecked(addr.into()).into(),
        Value::RegAddr(reg) => cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(),
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };
    cpu.set_reg(IP, ip);

    Pass
}
pub unsafe fn MOV(cpu: &mut Cpu, Args2(a, b): Args2) -> Status {
    match a {
        Value::Reg(regA) => {
            cpu.unset_flag(Flags::RS << regA as u16);
            match b {
                Value::Reg(regB) => cpu.set_reg(regA, cpu.get_reg(regB)),
                Value::Imm(imm) => cpu.set_reg(regA, imm.into()),
                Value::Addr(addr) => cpu.set_reg(regA, cpu.ram.get_word_unchecked(addr.into()).into()),
                other => return cpu.fail(RuntimeError::TypeError(other)),
            }
        },
        Value::RegI(regA) => {
            cpu.set_flag(Flags::RS << regA as u16);
            match b {
                Value::RegI(regB) => cpu.set_reg(regA, cpu.get_reg(regB)),
                Value::ImmI(imm) => cpu.set_reg(regA, imm.raw().into()),
                Value::Addr(addr) => cpu.set_reg(regA, cpu.ram.get_word_unchecked(addr.into()).into()),
                other => return cpu.fail(RuntimeError::TypeError(other)),
            }
        }
        Value::Addr(addr) => {
            match b {
                Value::Reg(regB)     => cpu.ram.store_word_unchecked(addr.into(), cpu.get_reg(regB).into()),
                Value::RegI(regB)    => cpu.ram.store_word_unchecked(addr.into(), cpu.get_reg(regB)),
                Value::Imm(imm)    => cpu.ram.store_word_unchecked(addr.into(), imm.into()),
                Value::ImmI(imm)   => cpu.ram.store_word_unchecked(addr.into(), imm.raw().into()),
                Value::String(s) => cpu.ram.store_string(addr.into(), s).unwrap(),
                other => return cpu.fail(RuntimeError::TypeError(other)),
            }
        },
        Value::RegAddr(index) => {
            let addr = cpu.get_reg(index);
            match b {
                Value::Reg(regB)     => cpu.ram.store_word_unchecked(addr.into(), cpu.get_reg(regB).into()),
                Value::RegI(regB)    => cpu.ram.store_word_unchecked(addr.into(), cpu.get_reg(regB)),
                Value::Imm(imm)    => cpu.ram.store_word_unchecked(addr.into(), imm.into()),
                Value::ImmI(imm)   => cpu.ram.store_word_unchecked(addr.into(), imm.raw().into()),
                Value::String(s) => cpu.ram.store_string(addr.into(), s).unwrap(),
                other => return cpu.fail(RuntimeError::TypeError(other)),
            }
        },
        other => return cpu.fail(RuntimeError::TypeError(other)),
    }

    Pass
}
// pub pub unsafe fn NEG(cpu: &mut Cpu) {todo!()}
pub unsafe fn NOP(_cpu: &mut Cpu, _: Args0) -> Status { Pass }
pub unsafe fn POP(cpu: &mut Cpu, Args1(a): Args1) -> Status {
    cpu.set_reg(SP, cpu.get_reg(SP)-2);
    if cpu.get_reg(SP) < 0x8000 { return cpu.fail(RuntimeError::PopEmptyStack) }

    let val = cpu.ram.get_word_unchecked(cpu.sp.into()).into();
    match a {
        Value::Reg(index)  => cpu.set_reg(index, val),
        Value::Addr(addr) => cpu.ram.store_word_unchecked(addr.into(), val),
        other => return cpu.fail(RuntimeError::TypeError(other)),
    }


    Pass
}
pub unsafe fn PUSH(cpu: &mut Cpu, Args1(a): Args1) -> Status {
    let a = match a {
        Value::Reg(index)  => cpu.get_reg(index),
        Value::Addr(addr) => cpu.ram.get_word_unchecked(addr.into()).into(),
        Value::RegAddr(index) => cpu.ram.get_word_unchecked(cpu.get_reg(index).into()).into(),
        Value::Imm(value) => value,
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };
    if cpu.sp.get() >= 0xD000 { return cpu.fail(RuntimeError::StackOverflow) }
    unsafe { cpu.ram.store_word_unchecked((cpu.get_reg(SP)).into(), a); }
    cpu.set_reg(SP, cpu.get_reg(SP)+2);

    Pass
}
pub unsafe fn REM(cpu: &mut Cpu, Args2(a,b): Args2) -> Status {
    let a = match a {
        Value::Reg(index) => index,
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };
    let a_val = cpu.get_reg(a);
    let b = match b {
        Value::Reg(reg) => cpu.get_reg(reg),
        Value::Addr(adr) => cpu.ram.get_word_unchecked(adr.into()).into(),
        Value::RegAddr(reg) => cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(),
        Value::Imm(imm) => imm,
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };

    

    cpu.set_reg(a, a_val % b);

    Pass
}
pub unsafe fn SUB(cpu: &mut Cpu, Args2(a,b): Args2) -> Status {
    let (a, signed) = match a {
        Value::Reg(index) => (index, false),
        Value::RegI(index) => (index, true),
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };
    if signed {
        let a_val = WordI::from_raw(cpu.get_reg(a));
        let b = match b {
            Value::RegI(reg) => WordI::from_raw(cpu.get_reg(reg)),
            Value::Addr(adr) => WordI::from_raw(cpu.ram.get_word_unchecked(adr.into()).into()),
            Value::RegAddr(reg) => cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(),
            Value::ImmI(imm) => imm,
            other => return cpu.fail(RuntimeError::TypeError(other)),
        };

        let result = i16::from(a_val) as i32 - i16::from(b) as i32;

        if result > i16::MAX.into() {
            cpu.set_flag(Flags::OF);
            cpu.set_reg(a, WordI::from((result % (i16::MAX as i32)) as i16).raw().into());
        } else if result < i16::MIN.into() {
            cpu.set_flag(Flags::OF);
            cpu.set_reg(a, WordI::from(-(-result % -(i16::MIN as i32)) as i16).raw().into());
        } else {
            cpu.set_reg(a, (a_val - b).raw().into());
        }
    } else {
        let a_val = cpu.get_reg(a);
        let b = match b {
            Value::Reg(reg) => cpu.get_reg(reg),
            Value::Addr(adr) => cpu.ram.get_word_unchecked(adr.into()).into(),
            Value::RegAddr(reg) => cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(),
            Value::Imm(imm) => imm,
            other => return cpu.fail(RuntimeError::TypeError(other)),
        };

        let result = u16::from(a_val) as u32 - u16::from(b) as u32;

        if result > u16::MAX.into() {
            cpu.set_flag(Flags::OF);
            cpu.set_reg(a, ((result % (u16::MAX as u32)) as u16).into());
        } else {
            cpu.set_reg(a, a_val - b);
        }
    }

    Pass
}
pub unsafe fn NEG(cpu: &mut Cpu, Args1(a): Args1) -> Status {
    match a {
        Value::RegI(index) =>    {
            cpu.set_reg(index, (-WordI::from(cpu.get_reg_signed(index))).raw().into());
        }
        other => return cpu.fail(RuntimeError::TypeError(other)),
    }

    Pass
}
pub unsafe fn CALL(cpu: &mut Cpu, Args1(a): Args1) -> Status {
    let called_from = cpu.get_reg(IP);
    let ip = match a {
        Value::Reg(reg) => cpu.get_reg(reg),
        Value::Imm(imm) => imm,
        Value::Addr(addr) => cpu.ram.get_word_unchecked(addr.into()).into(),
        Value::RegAddr(reg) => cpu.ram.get_word_unchecked(cpu.get_reg(reg).into()).into(),
        other => return cpu.fail(RuntimeError::TypeError(other)),
    };
    cpu.set_reg(IP, ip);

    let sp = cpu.ram.get_word_unchecked(0xDFFE);
    unsafe { cpu.ram.store_word_unchecked(0xDFFE, (sp+2).into()); } // Increment stack pointer
    unsafe { cpu.ram.store_word_unchecked(0xD000+sp, called_from); }

    Pass
}
pub unsafe fn RET(cpu: &mut Cpu, _: Args0) -> Status {
    let sp = cpu.ram.get_word_unchecked(0xDFFE);
    let return_to = cpu.ram.get_word_unchecked(0xD000+sp-2);
    unsafe { cpu.ram.store_word_unchecked(0xDFFE, (sp-2).into()); } // Decrement stack pointer

    cpu.set_reg(IP, return_to.into());

    Pass
}