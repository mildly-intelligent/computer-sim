use computer::prelude::*;

use std::{env, fs};

#[cfg(debug_assertions)]
const LOG_LEVEL: log::LevelFilter = log::LevelFilter::Debug;
#[cfg(not(debug_assertions))]
const LOG_LEVEL: log::LevelFilter = log::LevelFilter::Warn;

fn main() {
    let path = &env::args().collect::<Vec<_>>()[1];
    let asm = fs::read_to_string(path).expect("couldn't read file");

    env_logger::Builder::new()
        .write_style(env_logger::WriteStyle::Always)
        .format_timestamp(None)
        .format_target(false)
        .filter_level(LOG_LEVEL)
        .init();

    let mut cpu = Cpu::default();
    if let Err(e) = cpu.store_program(asm) { log::error!("{e}") }

    let err = cpu.run().err();
    if let Some(e) = err { e.log() }

    log::info!("Final CPU state:\n{cpu}");
}
