
use super::tokenize::{self, Token::{self, *}, UnqualifiedToken as uq};
use crate::{cpu::Value, proc::{InstructionCall, assembler::Error}};
use crate::proc::Instruction as InstructionSet;

const ASM: &'static str = "
    ; This is a test comment
    MOV %ax 6
    ADD 0x0050
    MOV $0x5009 %bx ; test
    HLT";

#[test]
fn to_unqualified() {
    assert_eq!(uq::try_from(String::from("MOV")).unwrap(), uq::Instruction(String::from("MOV")));

    assert_eq!(uq::try_from(String::from("$0x5022")).unwrap(), uq::Address(String::from("5022")));
    assert_eq!(uq::try_from(String::from("%ax")).unwrap(), uq::Register(String::from("ax")));
    // Not a real register but should still pass into unqualified
    assert_eq!(uq::try_from(String::from("%fx")).unwrap(), uq::Register(String::from("fx")));

    assert_eq!(uq::try_from(String::from("0x5022")).unwrap(), uq::ImmediateHex(String::from("5022")));
    // Not a valid number but should still pass into unqualified
    assert_eq!(uq::try_from(String::from("0x55022")).unwrap(), uq::ImmediateHex(String::from("55022")));
    assert_eq!(uq::try_from(String::from("64")).unwrap(), uq::Immediate(String::from("64")));
}

#[test]
fn to_unqualified_fail() {
    assert_eq!(uq::try_from(String::from("fds7df")).unwrap_err(), Error::InvalidWord(String::from("fds7df")));
    assert_eq!(uq::try_from(String::from("^ax")).unwrap_err(), Error::InvalidWord(String::from("^ax")));
}

#[test]
fn to_qualified() {
    assert_eq!(Token::try_from(uq::Instruction(String::from("MOV"))).unwrap(), Instruction(InstructionSet::MOV));

    assert_eq!(Token::try_from(uq::Address(String::from("5022"))).unwrap(), Operand(Box::new(Address(0x5022))));
    assert_eq!(Token::try_from(uq::Register(String::from("ax"))).unwrap(), Operand(Box::new(Register(0))));

    assert_eq!(Token::try_from(uq::ImmediateHex(String::from("5A22"))).unwrap(), Operand(Box::new(Immediate(0x5A22))));
    assert_eq!(Token::try_from(uq::Immediate(String::from("64"))).unwrap(), Operand(Box::new(Immediate(64))));
}

#[test]
fn to_qualified_fail() {
    assert_eq!(Token::try_from(uq::Instruction(String::from("FJI"))).unwrap_err(), Error::UnknownInstruction(String::from("FJI")));
    assert_eq!(Token::try_from(uq::Register(String::from("fx"))).unwrap_err(), Error::UnknownRegister(String::from("fx")));
    assert_eq!(Token::try_from(uq::Immediate(String::from("78534989"))).unwrap_err(), Error::NumericOverflow(String::from("78534989")));
    assert_eq!(Token::try_from(uq::Immediate(String::from("783h9"))).unwrap_err(), Error::NumericParseError(String::from("783h9")));
    assert_eq!(Token::try_from(uq::ImmediateHex(String::from("63266"))).unwrap_err(), Error::NumericOverflow(String::from("0x63266")));
    assert_eq!(Token::try_from(uq::ImmediateHex(String::from("63*6"))).unwrap_err(), Error::HexParseError(String::from("0x63*6")));
}

#[test]
fn tokenize_pass1() {
    assert_eq!(tokenize::tokenize_pass1(ASM.to_string()).unwrap(), vec![
        Comment,
        Word(String::from("MOV")), Word(String::from("%ax")), Word(String::from("6")),
        Word(String::from("ADD")), Word(String::from("0x0050")),
        Word(String::from("MOV")), Word(String::from("$0x5009")), Word(String::from("%bx")), Comment,
        Word(String::from("HLT")),
    ]);
}

#[test]
fn tokenize_pass2() {
    let pass1 = tokenize::tokenize_pass1(ASM.to_string()).unwrap();

    assert_eq!(tokenize::tokenize_pass2(pass1).unwrap(), vec![
        Comment,
        Unqualified(uq::Instruction(String::from("MOV"))), Unqualified(uq::Register(String::from("ax"))), Unqualified(uq::Immediate(String::from("6"))),
        Unqualified(uq::Instruction(String::from("ADD"))), Unqualified(uq::ImmediateHex(String::from("0050"))),
        Unqualified(uq::Instruction(String::from("MOV"))), Unqualified(uq::Address(String::from("5009"))), Unqualified(uq::Register(String::from("bx"))), Comment,
        Unqualified(uq::Instruction(String::from("HLT"))),
    ]);
}

#[test]
fn tokenize_pass3() {
    let pass1 = tokenize::tokenize_pass1(ASM.to_string()).unwrap();
    let pass2 = tokenize::tokenize_pass2(pass1).unwrap();

    assert_eq!(tokenize::tokenize_pass3(pass2).unwrap(), vec![
        Comment,
        Instruction(InstructionSet::MOV), Operand(Box::new(Register(0))), Operand(Box::new(Immediate(6))),
        Instruction(InstructionSet::ADD), Operand(Box::new(Immediate(0x0050))),
        Instruction(InstructionSet::MOV), Operand(Box::new(Address(0x5009))), Operand(Box::new(Register(1))), Comment,
        Instruction(InstructionSet::HLT),
    ]);
}

#[test]
fn tokenize_pass4() {
    let pass1 = tokenize::tokenize_pass1(ASM.to_string()).unwrap();
    let pass2 = tokenize::tokenize_pass2(pass1).unwrap();
    let pass3 = tokenize::tokenize_pass3(pass2).unwrap();

    assert_eq!(tokenize::tokenize_pass4(pass3).unwrap(), vec![
        Comment,
        Op(Box::new(Instruction(InstructionSet::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Register(0)))), Box::new(Operand(Box::new(Immediate(6))))))),
        Op(Box::new(Instruction(InstructionSet::ADD)), Box::new(Operands1(Box::new(Operand(Box::new(Immediate(0x0050))))))),
        Op(Box::new(Instruction(InstructionSet::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Address(0x5009)))), Box::new(Operand(Box::new(Register(1))))))), Comment,
        Op(Box::new(Instruction(InstructionSet::HLT)), Box::new(Operands0)),
    ]);
}

#[test]
fn tokenize_pass4_fail() {
    assert_eq!(
        tokenize::tokenize_pass4(vec![Instruction(InstructionSet::MOV), Operand(Box::new(Register(0))), Operand(Box::new(Register(0))), Operand(Box::new(Register(0)))]).unwrap_err(),
        Error::SyntaxError(Operand(Box::new(Register(0))))
    );
    assert_eq!(
        tokenize::tokenize_pass4(vec![Instruction(InstructionSet::MOV), Operand(Box::new(Register(0))), Instruction(InstructionSet::MOV)]).unwrap_err(),
        Error::NotAnOperand(Instruction(InstructionSet::MOV))
    );
}

#[test]
fn tokenize() {
    assert_eq!(tokenize::tokenize(ASM.to_string()).unwrap(), vec![
        Comment,
        Op(Box::new(Instruction(InstructionSet::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Register(0)))), Box::new(Operand(Box::new(Immediate(6))))))),
        Op(Box::new(Instruction(InstructionSet::ADD)), Box::new(Operands1(Box::new(Operand(Box::new(Immediate(0x0050))))))),
        Op(Box::new(Instruction(InstructionSet::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Address(0x5009)))), Box::new(Operand(Box::new(Register(1))))))), Comment,
        Op(Box::new(Instruction(InstructionSet::HLT)), Box::new(Operands0)),
    ]);
}

#[test]
fn assemble_pass1() {
    let tokens = vec![
        Comment,
        Op(Box::new(Instruction(InstructionSet::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Register(0)))), Box::new(Operand(Box::new(Immediate(6))))))),
        Op(Box::new(Instruction(InstructionSet::ADD)), Box::new(Operands1(Box::new(Operand(Box::new(Immediate(0x0050))))))),
        Op(Box::new(Instruction(InstructionSet::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Address(0x5009)))), Box::new(Operand(Box::new(Register(1))))))), Comment,
        Op(Box::new(Instruction(InstructionSet::HLT)), Box::new(Operands0)),
    ];

    assert_eq!(super::assemble_pass1(tokens).unwrap(), vec![
        InstructionCall::try_new(InstructionSet::MOV, Some(Value::Reg(0)),      Some(Value::Imm(6))).unwrap(),
        InstructionCall::try_new(InstructionSet::ADD, Some(Value::Imm(0x0050)), None).unwrap(),
        InstructionCall::try_new(InstructionSet::MOV, Some(Value::Adr(0x5009)), Some(Value::Reg(1))).unwrap(),
        InstructionCall::try_new(InstructionSet::HLT, None, None).unwrap(),
    ]);
}

#[test]
fn assemble_pass2() {
    let calls = vec![
        InstructionCall::try_new(InstructionSet::MOV, Some(Value::Reg(0)),      Some(Value::Imm(6))).unwrap(),
        InstructionCall::try_new(InstructionSet::ADD, Some(Value::Imm(0x0050)), None).unwrap(),
        InstructionCall::try_new(InstructionSet::MOV, Some(Value::Adr(0x5009)), Some(Value::Reg(1))).unwrap(),
        InstructionCall::try_new(InstructionSet::HLT, None, None).unwrap(),
    ];

    assert_eq!(super::assemble_pass2(calls).unwrap(), vec![
        0x13, 0b0000_0111, 0x00, 0x06, 0x00,
        0x0A, 0b0000_1100, 0x50, 0x00,
        0x13, 0b0000_1001, 0x09, 0x50, 0x01,
        0x01, 0b0000_0000,
    ]);
}

#[test]
fn assemble() {
    assert_eq!(super::assemble(ASM.to_string()).unwrap(), vec![
        0x13, 0b0000_0111, 0x00, 0x06, 0x00,
        0x0A, 0b0000_1100, 0x50, 0x00,
        0x13, 0b0000_1001, 0x09, 0x50, 0x01,
        0x01, 0b0000_0000,
    ]);
}