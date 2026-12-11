use computer::prelude::*;

use std::{env, fs};

fn main() {
    let path = &env::args().collect::<Vec<_>>()[1];
    let asm = fs::read_to_string(path).expect("couldn't read file");

    let mut cpu = Cpu::default();
    if let Err(e) = cpu.store_program(asm) { panic!("{e}") }

    let err = cpu.run().err();
    if let Some(e) = err { panic!("{e}"); }

    println!("{cpu}");
}
