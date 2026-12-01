/// Contains objects for handling memory
pub mod memory;
/// Contains objects for the CPU and processing
pub mod cpu;
pub mod values;
/// Code for processing and running machine code
pub mod proc;
pub mod error;

pub mod prelude {
    pub use crate::cpu::Cpu;
    pub use crate::proc::assembler::assemble;
    pub use crate::memory::{Ram, Register};
}