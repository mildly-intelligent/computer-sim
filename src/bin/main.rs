use computer::prelude::*;

use std::{env, fs};

fn main() {
    let path = &env::args().collect::<Vec<_>>()[1];
    let asm = fs::read_to_string(path).expect("couldn't read file");

    let mut cpu = Cpu::default();
    let _ = cpu.ram.store_program(asm);
    cpu.ram.store_bytes(0x0600, vec![b'm', b'r', b'r', b'p', b' ', b'm', b'r', b'a', b'o', b'w', b'~', b' ', b':', b'3']);

    println!("{}\n\n\n", cpu.ram);
    println!("{:X}\n\n\n", cpu.ram);
    println!("{:04X}\n\n\n", cpu.ram);
    println!("{:#X}\n\n\n", cpu.ram);
    println!("{:#04X}\n\n\n", cpu.ram);

    // let err = cpu.run().err();
    // if let Some(e) = err { println!("{e}"); }
}
