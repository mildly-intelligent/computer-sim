use crate::internal_prelude::*;

use std::hash::{DefaultHasher, Hash, Hasher};

type TokenizeResult = Result<Vec<Token>, AssemblerError>;

/// Easy to parse chunk of code
#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    /// Full instruction call
    Op(Box<Token>, Box<Token>),
    /// Instruction name
    Instruction(crate::proc::IS),
    /// Group of [Token::Operand]s for no operand instructions
    Operands0,
    /// Group of [Token::Operand]s for single operand instructions
    Operands1(Box<Token>),
    /// Group of [Token::Operand]s for double operand instructions
    Operands2(Box<Token>, Box<Token>),
    /// A single operand
    Operand(Box<Token>),
    /// Comment
    Comment,
    /// Comment at the end of a line
    InlineComment,
    /// Blank line (unused)
    Blank,
    /// Immediate value
    Immediate(WordU),
    /// Immediate signed value
    SignedImmediate(WordI),
    /// Address in memory
    Address(WordU),
    /// Cpu [register](crate::memory::Register)
    Register(u8),
    /// Cpu [register](crate::memory::Register) accessed as an integer
    SignedRegister(u8),
    /// Use value of register as address in memory
    RegisterAddress(u8),
    /// Line that creates a new [Token::Label]
    NewLabel(u64),
    /// String
    StringText(String),
    /// Pointer to a line in the code
    Label(u64),
    /// Unprocessed word in the asm
    Word(String),
    /// Unprocessed list of [Token::StringText]s and [Token::Word]s
    Line(Box<Vec<Token>>),
    /// Token who's type is known but qualified value is not (e.g. `%ax` vs `0`)
    #[allow(private_interfaces)]
    Unqualified(UnqualifiedToken),
}
impl Token {
    /// Returns true if the token can be used in [Token::Operand]
    pub fn is_operand(&self) -> bool {
        match self {
            Self::Op(_,_)         |
            Self::Instruction(_)  |
            Self::Operands0       |
            Self::Operands1(_)    |
            Self::Operands2(_,_)  |
            Self::Operand(_)      |
            Self::Comment         |
            Self::InlineComment   |
            Self::Blank           |
            Self::Line(_)         |
            Self::NewLabel(_)     |
            Self::Word(_)         |
            Self::Unqualified(_) => false,
            Self::Immediate(_)    |
            Self::SignedImmediate(_)    |
            Self::Address(_)      |
            Self::Register(_)     |
            Self::StringText(_)   |
            Self::SignedRegister(_)     |
            Self::RegisterAddress(_)     |
            Self::Label(_)       => true,
        }
    }
}
impl TryFrom<UnqualifiedToken> for Token {
    type Error = AssemblerError;

    fn try_from(value: UnqualifiedToken) -> Result<Self, Self::Error> {
        let token = match value {
            UnqualifiedToken::Instruction(op) => {
                crate::proc::IS::try_from(op)
                    .and_then(|a| Ok(Token::Instruction(a)))
            },
            UnqualifiedToken::Immediate(imm) => {
                let value = imm.parse::<u16>()
                    .or_else(|a| Err(match a.kind() {
                        std::num::IntErrorKind::PosOverflow => AssemblerError::NumericOverflow(imm),
                        _ => AssemblerError::NumericParseError(imm),
                    }))?;
                Ok(Token::Immediate(value.into()))
            },
            UnqualifiedToken::ImmediateHex(imm) => {
                if !imm.chars().all(|a| char::is_ascii_hexdigit(&a)) {
                    Err(AssemblerError::HexParseError("0x".to_owned() + &imm.clone()))?
                }
                let value = u16::from_str_radix(imm.as_str(), 16)
                    .or_else(|a| Err(match a.kind() {
                        std::num::IntErrorKind::PosOverflow => AssemblerError::NumericOverflow("0x".to_owned() + &imm),
                        _ => AssemblerError::HexParseError("0x".to_owned() + &imm),
                    }))?;
                Ok(Token::Immediate(value.into()))
            },
            UnqualifiedToken::SignedImmediate(imm) => {
                let value = imm.parse::<i16>()
                    .or_else(|a| Err(match a.kind() {
                        std::num::IntErrorKind::PosOverflow => AssemblerError::NumericOverflow(imm),
                        _ => AssemblerError::NumericParseError(imm),
                    }))?;
                Ok(Token::SignedImmediate(value.into()))
            },
            UnqualifiedToken::SignedImmediateHex(imm) => {
                if !imm.chars().all(|a| char::is_ascii_hexdigit(&a)) {
                    Err(AssemblerError::HexParseError("0x".to_owned() + &imm.clone()))?
                }
                let value = i16::from_str_radix(imm.as_str(), 16)
                    .or_else(|a| Err(match a.kind() {
                        std::num::IntErrorKind::PosOverflow => AssemblerError::NumericOverflow("0x".to_owned() + &imm),
                        _ => AssemblerError::HexParseError("0x".to_owned() + &imm),
                    }))?;
                Ok(Token::SignedImmediate(value.into()))
            },
            UnqualifiedToken::Address(adr) => {
                if !adr.chars().all(|a| char::is_ascii_hexdigit(&a)) {
                    Err(AssemblerError::HexParseError("$0x".to_owned() + &adr.clone()))?
                }
                let value = u16::from_str_radix(adr.as_str(), 16)
                    .or_else(|a| Err(match a.kind() {
                        std::num::IntErrorKind::PosOverflow => AssemblerError::NumericOverflow("$0x".to_owned() + &adr),
                        _ => AssemblerError::HexParseError("$0x".to_owned() + &adr),
                    }))?;
                Ok(Token::Address(value.into()))
            },
            UnqualifiedToken::Register(reg) => {
                match reg.as_str() {
                    "ax" => Ok(Token::Register(0)),
                    "bx" => Ok(Token::Register(1)),
                    "cx" => Ok(Token::Register(2)),
                    "dx" => Ok(Token::Register(3)),
                    "sp" => Ok(Token::Register(4)),
                    "ip" => Ok(Token::Register(5)),
                    _ => Err(AssemblerError::UnknownRegister(reg)),
                }
            },
            UnqualifiedToken::SignedRegister(reg) => {
                match reg.as_str() {
                    "ax" => Ok(Token::SignedRegister(0)),
                    "bx" => Ok(Token::SignedRegister(1)),
                    "cx" => Ok(Token::SignedRegister(2)),
                    "dx" => Ok(Token::SignedRegister(3)),
                    "sp" => Ok(Token::SignedRegister(4)),
                    "ip" => Ok(Token::SignedRegister(5)),
                    _ => Err(AssemblerError::UnknownRegister(reg)),
                }
            },
            UnqualifiedToken::RegisterAddress(reg) => {
                match reg.as_str() {
                    "ax" => Ok(Token::RegisterAddress(0)),
                    "bx" => Ok(Token::RegisterAddress(1)),
                    "cx" => Ok(Token::RegisterAddress(2)),
                    "dx" => Ok(Token::RegisterAddress(3)),
                    "sp" => Ok(Token::RegisterAddress(4)),
                    "ip" => Ok(Token::RegisterAddress(5)),
                    _ => Err(AssemblerError::UnknownRegister(reg)),
                }
            },
            UnqualifiedToken::NewLabel(lbl) => {
                if lbl == "start" { return Ok(Self::NewLabel(0x0000000000000000)) }
                let mut hasher = DefaultHasher::new();
                lbl.hash(&mut hasher);
                Ok(Self::NewLabel(hasher.finish()))
            },
            UnqualifiedToken::Label(lbl) => {
                if lbl == "start" { Err(AssemblerError::CannotUseStart)? }
                let mut hasher = DefaultHasher::new();
                lbl.hash(&mut hasher);
                Ok(Self::Label(hasher.finish()))
            },
        }?;

        Ok(if token.is_operand() {
            Token::Operand(Box::new(token))
        } else {
            token
        })
    }
}

/// Raw string representations of a token.
/// These tokens are not given qualified values.
/// For example, the difference between `UnqualifiedToken::Register("ax")` and `Token::Register(0)`
#[derive(Debug, PartialEq, Clone)]
pub(super) enum UnqualifiedToken {
    /// See [Token::Instruction]
    Instruction(String),
    /// Immediate value (decimal)
    Immediate(String),
    /// Immediate value (hexadecimal)
    ImmediateHex(String),
    /// Signed immediate value (decimal)
    SignedImmediate(String),
    /// Signed immediate value (hexadecimal)
    SignedImmediateHex(String),
    /// See [Token::Address]
    Address(String),
    /// See [Token::Register]
    Register(String),
    /// See [Token::SignedRegister]
    SignedRegister(String),
    /// See [Token::RegisterAddress]
    RegisterAddress(String),
    /// See [Token::NewLabel]
    NewLabel(String),
    /// See [Token::Label]
    Label(String),
}
impl TryFrom<String> for UnqualifiedToken {
    type Error = AssemblerError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.starts_with('%') {
            Ok(Self::Register(value.strip_prefix('%').unwrap_or(&value).to_string()))
        } else if value.starts_with("+%") {
            Ok(Self::SignedRegister(value.strip_prefix("+%").unwrap_or(&value).to_string()))
        } else if value.starts_with("$0x") {
            Ok(Self::Address(value.strip_prefix("$0x").unwrap_or(&value).to_string()))
        } else if value.starts_with("$%") {
            Ok(Self::RegisterAddress(value.strip_prefix("$%").unwrap_or(&value).to_string()))
        } else if value.starts_with("0x") {
            Ok(Self::ImmediateHex(value.strip_prefix("0x").unwrap_or(&value).to_string()))
        } else if value.chars().all(char::is_numeric) {
            Ok(Self::Immediate(value))
        } else if value.starts_with("+0x") || value.starts_with("-0x") {
            let sign = value.chars().nth(0).unwrap().to_string();
            Ok(Self::SignedImmediateHex(sign.clone() + value.strip_prefix(&(sign + "0x")).unwrap_or(&value)))
        } else if (value.starts_with('+') || value.starts_with('-')) && value.strip_prefix(['-', '+']).unwrap().chars().all(char::is_numeric) {
            Ok(Self::SignedImmediate(value))
        } else if value.starts_with('_') && value.ends_with(':') {
            Ok(Self::NewLabel(value.strip_circumfix('_', ':').unwrap_or(&value).to_string()))
        } else if value.starts_with('_') {
            Ok(Self::Label(value.strip_prefix('_').unwrap_or(&value).to_string()))
        } else if value.chars().all(char::is_alphabetic) {
            Ok(Self::Instruction(value))
        } else {
            Err(Self::Error::InvalidWord(value))
        }
    }
}

/// First pass of the tokenization process.
/// 
/// Isolates strings.
pub(super) fn tokenize_pass1(asm: String) -> TokenizeResult {
    let lines = asm.split('\n').collect::<Vec<_>>();
    let mut tokens = Vec::new();
    let string_regex = regex::Regex::new("\"[^\"]*\"");

    for line in lines {
        
    }
}

/// Second pass of the tokenization process.
/// 
/// Separates out [comments](Token::Comment) and [blank lines](Token::Blank)
/// and splits lines into individual [words](Token::Word) (separates by space)
pub(super) fn tokenize_pass2(tokens: Vec<Token>) -> TokenizeResult {
    let lines = asm.split('\n').collect::<Vec<_>>();
    let mut tokens = Vec::new();

    for line in lines {
        let line = line.trim().split(';').collect::<Vec<_>>();
        let has_comment = line.len() > 1;
        let full_comment = line[0].is_empty();

        let mut words = line[0]
            .trim()
            .split(' ')
            .filter(|a| *a != "")
            .map(|a| Token::Word(a.to_string()))
            .collect::<Vec<_>>();

        if words.len() == 0 && !has_comment { tokens.push(Token::Blank); }
        tokens.append(&mut words);
        if has_comment {
            if full_comment { tokens.push(Token::Comment); }
            else { tokens.push(Token::InlineComment); }
        }
    }

    Ok(tokens)
}

/// Third pass of the tokenization process
/// 
/// Converts [Token::Word] into [unqualified tokens](UnqualifiedToken).
pub(super) fn tokenize_pass3(tokens: Vec<Token>) -> TokenizeResult {
    let mut tokens_out = Vec::new();

    for token in tokens {
        tokens_out.push(match token {
            Token::Word(token) => Token::Unqualified(UnqualifiedToken::try_from(token)?),
            other => other,
        })
    }

    Ok(tokens_out)
}

/// Fourth pass of the tokenization process
/// 
/// Converts the [unqualified tokens](UnqualifiedToken) into qualified [Token]s. 
pub(super) fn tokenize_pass4(tokens: Vec<Token>) -> TokenizeResult {
    let mut tokens_out = Vec::new();

    for token in tokens {
        tokens_out.push(match token {
            Token::Unqualified(token) => Token::try_from(token)?,
            other => other,
        })
    }

    Ok(tokens_out)
}

/// Fifth pass of the tokenization process
/// 
/// Turns the flattened token list into a tree of nested [Token]s.
/// ## Examples
/// ```ignore
///     let start = vec![Instruction(0x13), Register(0), Immediate(6)];
///     // Nested tokens are all boxed, for illustrative purposes, those have been removed here
///     // In addition, values that should be `Word`s are `u16`s instead
///     assert_eq!(tokenize_pass4(start).unwrap(), vec![Op(Instruction(0x13)), Operands2(Operand(Register(0)), Operand(Immediate(6)))]);
/// ```
pub(super) fn tokenize_pass5<'a>(tokens: Vec<Token>) -> TokenizeResult {
    let mut tokens_out = Vec::new();
    
    let mut i = 0;
    while i < tokens.len() {
        let token = &tokens[i];

        tokens_out.push(match token {
            Token::Instruction(op) => {
                match op.clone().num_args() {
                    0 => {
                        Ok(Token::Op(Box::new(token.clone()), Box::new(Token::Operands0)))
                    },
                    1 => {
                        i+=1;
                        let operand = if !matches!(tokens[i], Token::Operand(_)) {
                            Err(AssemblerError::NotAnOperand(token.clone()))
                        } else {
                            Ok(Box::new(tokens[i].clone()))
                        }?;
                        Ok(Token::Op(Box::new(token.clone()), Box::new(Token::Operands1(operand))))
                    },
                    2 => {
                        i+=1;
                        let operand1 = if !matches!(tokens[i], Token::Operand(_)) {
                            Err(AssemblerError::NotAnOperand(token.clone()))
                        } else {
                            Ok(Box::new(tokens[i].clone()))
                        }?;

                        i+=1;
                        let operand2 = if !matches!(tokens[i], Token::Operand(_)) {
                            Err(AssemblerError::NotAnOperand(token.clone()))
                        } else {
                            Ok(Box::new(tokens[i].clone()))
                        }?;

                        Ok(Token::Op(Box::new(token.clone()), Box::new(Token::Operands2(operand1, operand2))))
                    },
                    _ => unreachable!(),
                }
            },
            Token::NewLabel(_) => Ok(token.clone()),
            Token::Blank    |
            Token::Comment => Ok(token.clone()),
            Token::InlineComment => Ok(token.clone()),
            _ => Err(AssemblerError::SyntaxError(token.clone())),
        }?);

        i+=1;
    }

    Ok(tokens_out)
}

/// Converts a string of assembly into a list of nested [Token]s
pub(super) fn tokenize(asm: String) -> TokenizeResult {
    let pass1 = tokenize_pass1(asm)?;
    let pass2 = tokenize_pass2(pass1)?;
    let pass3 = tokenize_pass3(pass2)?;
    let pass4 = tokenize_pass4(pass3)?;
    let pass5 = tokenize_pass5(pass4)?;
    Ok(pass5)
}