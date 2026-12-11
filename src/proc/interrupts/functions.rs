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