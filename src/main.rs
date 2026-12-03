use computer::prelude::*;

use std::{env, fs};

fn main() {
    let path = &env::args().collect::<Vec<_>>()[1];
    let asm = fs::read_to_string(path).expect("couldn't read file");

    let mut cpu = Cpu::default();
    if let Err(e) = cpu.ram.store_program(asm) { println!("{e}") }
    // cpu.ram.store_string(0x0600, "mrrp mraow~ :3");

    let err = cpu.run().err();
    if let Some(e) = err { println!("{e}"); }

    // println!("{:?}", cpu.ram.0[0x8000..0x8030].to_vec().chunks(2).map(|a| ((a[1] as u16) << 8) + a[0] as u16).collect::<Vec<_>>());

    println!("{}", cpu.ram);
}
