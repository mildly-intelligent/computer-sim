use computer::prelude::*;

use std::{env, fs};

fn main() {
    let path = &env::args().collect::<Vec<_>>()[1];
    dbg!(path);
    let asm = fs::read_to_string(path).expect("couldn't read file");
    dbg!(&asm);
    match assemble(asm) {
        Ok(asm) => println!("{}", asm.iter().map(|a| format!("{a:02X}")).collect::<Vec<_>>().join(" ")),
        Err(err) => println!("{err}"),
    }
}