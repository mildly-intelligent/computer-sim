use crate::{error::AssemblerError, values::Word};
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Debug, PartialEq, Clone)]
#[allow(private_interfaces)]
pub enum Token {
    Op(Box<Token>, Box<Token>),
    Instruction(crate::proc::Instruction),
    Operands0,
    Operands1(Box<Token>),
    Operands2(Box<Token>, Box<Token>),
    Operand(Box<Token>),
    Comment,
    Blank,
    Immediate(Word),
    Address(Word),
    Register(u8),
    NewLabel(u8),
    Label(u8),
    Word(String),
    Unqualified(UnqualifiedToken),
}
impl Token {
    pub fn is_operand(&self) -> bool {
        match self {
            Self::Op(_,_)         |
            Self::Instruction(_)  |
            Self::Operands0       |
            Self::Operands1(_)    |
            Self::Operands2(_,_)  |
            Self::Operand(_)      |
            Self::Comment         |
            Self::Blank           |
            Self::NewLabel(_)     |
            Self::Word(_)         |
            Self::Unqualified(_) => false,
            Self::Immediate(_)    |
            Self::Address(_)      |
            Self::Register(_)     |
            Self::Label(_)       => true,
        }
    }
}
impl TryFrom<UnqualifiedToken> for Token {
    type Error = AssemblerError;

    fn try_from(value: UnqualifiedToken) -> Result<Self, Self::Error> {
        let token = match value {
            UnqualifiedToken::Instruction(op) => {
                crate::proc::Instruction::try_from(op)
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
                    _ => Err(AssemblerError::UnknownRegister(reg)),
                }
            },
            UnqualifiedToken::NewLabel(lbl) => {
                let mut hasher = DefaultHasher::new();
                lbl.hash(&mut hasher);
                Ok(Self::NewLabel((hasher.finish() & 0x000000FF) as u8))
            },
            UnqualifiedToken::Label(lbl) => {
                let mut hasher = DefaultHasher::new();
                lbl.hash(&mut hasher);
                Ok(Self::Label((hasher.finish() & 0x000000FF) as u8))
            },
        }?;

        Ok(if token.is_operand() {
            Token::Operand(Box::new(token))
        } else {
            token
        })
    }
}

#[derive(Debug, PartialEq, Clone)]
pub(super) enum UnqualifiedToken {
    Instruction(String),
    Immediate(String),
    ImmediateHex(String),
    Address(String),
    Register(String),
    NewLabel(String),
    Label(String),
}
impl TryFrom<String> for UnqualifiedToken {
    type Error = AssemblerError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        if value.starts_with('%') {
            Ok(Self::Register(value.strip_prefix('%').unwrap_or(&value).to_string()))
        } else if value.starts_with("$0x") {
            Ok(Self::Address(value.strip_prefix("$0x").unwrap_or(&value).to_string()))
        } else if value.starts_with("0x") {
            Ok(Self::ImmediateHex(value.strip_prefix("0x").unwrap_or(&value).to_string()))
        } else if value.chars().all(char::is_numeric) {
            Ok(Self::Immediate(value))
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
/// Separates out [comments](Token::Comment) and splits lines into individual [words](Token::Word) (separates by space)
pub(super) fn tokenize_pass1<'a>(asm: String) -> Result<Vec<Token>, AssemblerError> {
    let lines = asm.split('\n').collect::<Vec<_>>();
    let mut tokens = Vec::new();

    for line in lines {
        let line = line.split(';').collect::<Vec<_>>();
        let has_comment = line.len() > 1;

        let mut words = line[0]
            .trim()
            .split(' ')
            .filter(|a| *a != "")
            .map(|a| Token::Word(a.to_string()))
            .collect::<Vec<_>>();

        if words.len() == 0 && !has_comment { tokens.push(Token::Blank); }
        tokens.append(&mut words);
        if has_comment { tokens.push(Token::Comment); }
    }

    Ok(tokens)
}

/// Second pass of the tokenization process
/// 
/// Converts [Token::Word] into unqualified tokens. See [UnqualifiedToken] for a description on what that means
pub(super) fn tokenize_pass2<'a>(tokens: Vec<Token>) -> Result<Vec<Token>, AssemblerError> {
    let mut tokens_out = Vec::new();

    for token in tokens {
        tokens_out.push(match token {
            Token::Word(token) => Token::Unqualified(UnqualifiedToken::try_from(token)?),
            other => other,
        })
    }

    Ok(tokens_out)
}

/// Third pass of the tokenization process
/// 
/// Converts the [unqualified](UnqualifiedToken) tokens into qualified tokens. 
pub(super) fn tokenize_pass3<'a>(tokens: Vec<Token>) -> Result<Vec<Token>, AssemblerError> {
    let mut tokens_out = Vec::new();

    for token in tokens {
        tokens_out.push(match token {
            Token::Unqualified(token) => Token::try_from(token)?,
            other => other,
        })
    }

    Ok(tokens_out)
}

/// Fourth pass of the tokenization process
/// 
/// Turns the flattened token list into a tree.
/// ## Examples
/// ```ignore
///     let start = vec![Instruction(0x13), Register(0), Immediate(6)];
///     // For illustrative purposes, things that would be wrapped in a `Box::new` have been replaced with a reference
///     assert_eq!(tokenize_pass4(start).unwrap(), vec![Op(&Instruction(0x13)), &Operands2(&Operand(&Register(0)), &Operand(&Immediate(6)))]);
/// ```
pub(super) fn tokenize_pass4<'a>(tokens: Vec<Token>) -> Result<Vec<Token>, AssemblerError> {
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
                    _ => panic!("unreachable"),
                }
            },
            Token::NewLabel(_) => Ok(token.clone()),
            Token::Blank    |
            Token::Comment => Ok(token.clone()),
            _ => Err(AssemblerError::SyntaxError(token.clone())),
        }?);

        i+=1;
    }

    Ok(tokens_out)
}

pub(super) fn tokenize(asm: String) -> Result<Vec<Token>, AssemblerError> {
    let pass1 = tokenize_pass1(asm)?;
    let pass2 = tokenize_pass2(pass1)?;
    let pass3 = tokenize_pass3(pass2)?;
    let pass4 = tokenize_pass4(pass3)?;
    Ok(pass4)
}