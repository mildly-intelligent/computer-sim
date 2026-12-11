#![allow(non_snake_case)]

use crate::internal_prelude::*;

pub fn PRINT(cpu: &mut Cpu) -> Status {
    let mut output = String::new();
    for addr in 0x6000..0x8000 {
        let byte = cpu.ram.get(addr);
        output.push(char::from_u32(byte.into()).unwrap());

        if byte == 0x00 { break }
    }

    println!("{output}");

    Pass
}