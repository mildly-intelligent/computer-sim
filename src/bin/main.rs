use computer::prelude::*;

use std::{env, fs};

fn main() {
    let path = &env::args().collect::<Vec<_>>()[1];
    let asm = fs::read_to_string(path).expect("couldn't read file");

    let mut cpu = Cpu::default();
    let _ = cpu.ram.store_program(asm);
    cpu.ram.store_word(0x0000, value);

    println!("{}", cpu.ram);
}
