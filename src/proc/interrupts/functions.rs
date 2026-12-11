use crate::internal_prelude::*;

pub fn print(cpu: &mut Cpu) -> Status {
    let mut output = String::new();
    for addr in 0x6000..0x8000 {
        let byte = cpu.ram.get(addr);
        output.push(char::from_u32(byte.into()).unwrap());

        if byte == 0x00 { break }
    }

    println!("{output}");

    Pass
}

pub fn print_reg(cpu: &mut Cpu) -> Status {
    let (reg, index) = match cpu.ram.get(0x6000) {
        3 => (cpu.get_reg(3), 3),
        2 => (cpu.get_reg(2), 2),
        1 => (cpu.get_reg(1), 1),
        0 |
        _ => (cpu.get_reg(0), 0),
    };

    println!("{} = {reg} ({reg:#04X}|{reg:#016b})", Arg::Reg(index));

    Pass
}

pub fn print_stack(cpu: &mut Cpu) -> Status {
    let map = match cpu.ram.get(0x6000) {
        2 => |b: WordU| format!("{b:#b}"),
        1 => |b: WordU| format!("{b:#X}"),
        0 |
        _ => |b: WordU| format!("{b}"),
    };

    for addr in (0x8000..cpu.get_reg(SP).into()).step_by(2) {
        print!("{}, ", map(cpu.ram.get_word(addr).into()))
    }

    Pass
}