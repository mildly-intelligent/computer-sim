use computer::prelude::*;

use std::{env, fs};

fn main() {
    let path = &env::args().collect::<Vec<_>>()[1];
    let asm = fs::read_to_string(path).expect("couldn't read file");
    let asm = format!("JMP _start\n{asm}");

    let mut cpu = Cpu::default();
    if let Err(e) = cpu.ram.store_program(asm) { println!("{e}") }

    let err = cpu.run().err();
    if let Some(e) = err { println!("{e}"); }

    println!("{cpu}");
}
