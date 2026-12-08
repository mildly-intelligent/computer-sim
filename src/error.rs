use crate::values::Value;

#[derive(Debug, PartialEq)]
pub enum AssemblerError {
    InvalidWord(String),
    NumericParseError(String),
    HexParseError(String),
    NumericOverflow(String),
    UnknownRegister(String),
    UnknownInstruction(String),
    SyntaxError(crate::proc::assembler::Token),
    NotAnOperand(crate::proc::assembler::Token),
    NotAnInstruction(crate::proc::assembler::Token),
    LabelDoesNotExist(String),
    CannotUseStart,
    StartNotFound,
    MissingFirstArgument
}
impl std::fmt::Display for AssemblerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidWord(word) => write!(f, "Unable to parse word '{word}'"),
            Self::NumericParseError(number) => write!(f, "Unable to parse '{number}' as a number"),
            Self::HexParseError(number) => write!(f, "Unable to parse '{number}' as a hexadecimal number"),
            Self::NumericOverflow(number) => write!(f, "'{number}' is outside the 16-bit range"),
            Self::UnknownRegister(reg) => write!(f, "The register '{reg}' does not exist"),
            Self::UnknownInstruction(op) => write!(f, "The instruction '{op}' does not exist"),
            Self::SyntaxError(token) => write!(f, "Token of type '{token:#?}' is out of place"),
            Self::NotAnOperand(token) => write!(f, "Token of type '{token:#?}' is not an operand"),
            Self::NotAnInstruction(token) => write!(f, "Token of type '{token:#?}' is not an instruction"),
            Self::LabelDoesNotExist(lbl) => write!(f, "The label '_{lbl}' does not exist"),
            Self::CannotUseStart => write!(f, "The label '_start' is a reserved label"),
            Self::StartNotFound => write!(f, "Cannot find the '_start' label, this is required to run the program"),
            Self::MissingFirstArgument => write!(f, "The first argument is None, but the second argument in the pair has value"),
        }
    }
}
impl std::error::Error for AssemblerError {}

#[derive(Debug, PartialEq)]
pub enum RuntimeError {
    UnknownOpCode(u8),
    MalformedTypeByte(u8),
    WrongNumberArgs{expect: usize, got: usize},
    StackOverflow,
    InstructionOverflow,
    TypeError(Value),
    Halt,
}
impl std::fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownOpCode(op) => write!(f, "The instruction code '0x{op:02X}' does not exist"),
            Self::MalformedTypeByte(types) => write!(f, "The type byte '0b{types:04b}' is malformed"),
            Self::WrongNumberArgs { expect, got } => write!(f, "Expected '{expect}' args, got '{got}'"),
            Self::StackOverflow => write!(f, "Stack Overflow"),
            Self::InstructionOverflow => write!(f, "Instruction pointer Overflow"),
            Self::TypeError(arg) => write!(f, "Argument type `{arg}` is not acceptable for this instruction"),
            Self::Halt => write!(f, "Program halted"),
        }
    }
}
impl std::error::Error for RuntimeError {}