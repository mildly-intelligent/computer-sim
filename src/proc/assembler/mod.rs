mod tokenize;

#[cfg(test)]
mod test;

#[derive(Debug)]
pub enum Error {
    InvalidWord(String),
    NumericParseError(String),
    HexParseError(String),
    NumericOverflow(String),
    UnknownRegister(String),
    UnknownInstruction(String),
    SyntaxError(tokenize::Token),
    NotAnOperand(tokenize::Token),
}
impl std::fmt::Display for Error {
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
        }
    }
}
impl std::error::Error for Error {}