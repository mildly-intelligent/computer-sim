use crate::internal_prelude::*;
use crate::values::Value;

/// Alias for a result with the error being [RuntimeError]
pub type CpuResult<T> = Result<T, RuntimeError>;

#[allow(private_bounds)]
pub trait ErrorTrait
  : std::error::Error
  + Into<ErrorType> {}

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
impl Into<ErrorType> for AssemblerError {
    fn into(self) -> ErrorType { ErrorType::Assembler(self) }
}
impl std::error::Error for AssemblerError {}
impl ErrorTrait for AssemblerError {}

#[derive(Debug, PartialEq)]
pub enum RuntimeError {
    UnknownOpCode(u8),
    UnknownInterrupt(u8),
    MalformedTypeByte(u8),
    WrongNumberArgs{expect: usize, got: usize},
    StackOverflow,
    InstructionOverflow,
    TypeError(Value),
    PopEmptyStack,
    ForbiddenMemoryWrite(u16),
    ForbiddenMemoryRead(u16),
    Halt,
}
impl std::fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownOpCode(op) => write!(f, "The instruction code '0x{op:02X}' does not exist"),
            Self::UnknownInterrupt(code) => write!(f, "The interrupt '0b{code:05b}' does not exist"),
            Self::MalformedTypeByte(types) => write!(f, "The type byte '0b{types:04b}' is malformed"),
            Self::WrongNumberArgs { expect, got } => write!(f, "Expected '{expect}' args, got '{got}'"),
            Self::StackOverflow => write!(f, "Stack Overflow"),
            Self::InstructionOverflow => write!(f, "Instruction pointer Overflow"),
            Self::TypeError(arg) => write!(f, "Argument type `{arg}` is not acceptable for this instruction"),
            Self::PopEmptyStack => write!(f, "Attempted to pop on an empty stack"),
            Self::ForbiddenMemoryWrite(addr) => write!(f, "Attempted to write to read-only memory at '$0x{addr:04X}'"),
            Self::ForbiddenMemoryRead(addr) => write!(f, "Attempted to read write-only memory at '$0x{addr:04X}'"),
            Self::Halt => write!(f, "Program halted"),
        }
    }
}
impl Into<ErrorType> for RuntimeError {
    fn into(self) -> ErrorType { ErrorType::Runtime(self) }
}
impl std::error::Error for RuntimeError {}
impl ErrorTrait for RuntimeError {}

#[derive(Debug)]
pub enum ExitCode {
    Error(u8),
    Warning(u8),
    // Info(u8),
}
impl std::fmt::Display for ExitCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Error(code) => write!(f, "Program exited with error code 'Err{code:X}'"),
            Self::Warning(code) => write!(f, "Program exited with warning code 'Wrn{code:X}'"),
            // Self::Info(code) => write!(f, "Program exited with code '{code:X}'"),
        }
    }
}
impl Into<ErrorType> for ExitCode {
    fn into(self) -> ErrorType { ErrorType::Interrupt(self) }
}
impl std::error::Error for ExitCode {}
impl ErrorTrait for ExitCode {}

#[derive(Debug)]
enum ErrorType {
    Assembler(AssemblerError),
    Runtime(RuntimeError),
    Interrupt(ExitCode),
    Halt
}

#[derive(Debug)]
pub struct Error {
    error: ErrorType,
    source: Option<u16>,
}
impl Error {
    #[allow(private_bounds)]
    pub fn new<E>(e: E, source: Option<u16>) -> Self
      where E: std::error::Error + Into<ErrorType>
    {
        Self {
            error: e.into(),
            source,
        }
    }

    pub fn log(&self) {
        match &self.error {
            ErrorType::Assembler(_) => error!("{self}"),
            ErrorType::Runtime(_) => error!("{self}"),
            ErrorType::Interrupt(e) => match e {
                ExitCode::Error(_) => error!("{self}"),
                ExitCode::Warning(_) => warn!("{self}"),
                // ExitCode::Info(code) => info!("{self}"),
            },
            ErrorType::Halt => todo!(),
        }
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(source) = self.source {
            write!(f, "Error on line {source}: ")?
        }
        match &self.error {
            ErrorType::Assembler(e) => write!(f, "AssemblerError: {e}"),
            ErrorType::Runtime(e) => write!(f, "RuntimeError: {e}"),
            ErrorType::Interrupt(e) => write!(f, "InterruptError: {e}"),
            ErrorType::Halt => write!(f, "Program halted"),
        }
    }
}
impl<E> From<E> for Error
  where E: std::error::Error + Into<ErrorType>
{
    fn from(value: E) -> Self { Self::new(value, None) }
}
impl From<ErrorType> for Error {
    fn from(value: ErrorType) -> Self { Self { error: value, source: None } }
}
impl std::error::Error for Error {}

/// Output status of an instruction
#[derive(Debug)]
pub enum Status {
    /// Ran successfully
    Pass,
    /// Ran successfully and told the computer to halt
    Halt,
    /// Failed
    Fail(u16, RuntimeError),
    /// Result of calling some interrupt function
    Intr(ExitCode),
}
impl Status {
    pub fn result(self) -> Result<(), Error> {
        match self {
            Status::Pass => Ok(()),
            Status::Halt => Err(ErrorType::Halt.into()),
            Status::Fail(source, e) => Err(Error::new(e, Some(source))),
            Status::Intr(e) => Err(Error::new(e, None)),
        }
    }
}