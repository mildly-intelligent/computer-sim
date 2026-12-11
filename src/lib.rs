/// Contains objects for handling memory
pub mod memory;
/// Contains objects for the CPU and processing
pub mod cpu;
/// Helper structs and enums for storing values
pub mod values;
/// Code for processing and running machine code
pub mod proc;
/// Error types
pub mod error;

mod internal_prelude {
    pub use crate::prelude::*;
    pub use crate::error::{*, Status::*};
    #[allow(unused_imports)]
    pub use log::{error, warn, info, debug, trace};
}

/// Reexports of useful items
pub mod prelude {
    pub use crate::cpu::{Cpu, registers::*};
    pub use crate::proc::{Interrupt, IS, InstructionCall, assembler::assemble};
    pub use crate::memory::{Ram, Register, Flags};
    pub use crate::values::*;
}