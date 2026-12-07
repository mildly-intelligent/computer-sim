
use std::collections::HashMap;

use super::tokenize::{self, Token::{self, *}, UnqualifiedToken as uq};
use crate::{error::AssemblerError, values::Arg};
use crate::{proc::{InstructionCall as IC, assembler::Line}};
use crate::proc::Instruction as IS;

const ASM: &'static str = "; This is a test comment
    MOV %ax 6
    INC %cx
    MOV $0x5009 %bx ; test

    _test:
        JMP _test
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
    assert_eq!(uq::try_from(String::from("fds7df")).unwrap_err(), AssemblerError::InvalidWord(String::from("fds7df")));
    assert_eq!(uq::try_from(String::from("^ax")).unwrap_err(), AssemblerError::InvalidWord(String::from("^ax")));
}

#[test]
fn to_qualified() {
    assert_eq!(Token::try_from(uq::Instruction(String::from("MOV"))).unwrap(), Instruction(IS::MOV));

    assert_eq!(Token::try_from(uq::Address(String::from("5022"))).unwrap(), Operand(Box::new(Address(0x5022.into()))));
    assert_eq!(Token::try_from(uq::Register(String::from("ax"))).unwrap(), Operand(Box::new(Register(0))));

    assert_eq!(Token::try_from(uq::ImmediateHex(String::from("5A22"))).unwrap(), Operand(Box::new(Immediate(0x5A22.into()))));
    assert_eq!(Token::try_from(uq::Immediate(String::from("64"))).unwrap(), Operand(Box::new(Immediate(64.into()))));
}

#[test]
fn to_qualified_fail() {
    assert_eq!(Token::try_from(uq::Instruction(String::from("FJI"))).unwrap_err(), AssemblerError::UnknownInstruction(String::from("FJI")));
    assert_eq!(Token::try_from(uq::Register(String::from("fx"))).unwrap_err(), AssemblerError::UnknownRegister(String::from("fx")));
    assert_eq!(Token::try_from(uq::Immediate(String::from("78534989"))).unwrap_err(), AssemblerError::NumericOverflow(String::from("78534989")));
    assert_eq!(Token::try_from(uq::Immediate(String::from("783h9"))).unwrap_err(), AssemblerError::NumericParseError(String::from("783h9")));
    assert_eq!(Token::try_from(uq::ImmediateHex(String::from("63266"))).unwrap_err(), AssemblerError::NumericOverflow(String::from("0x63266")));
    assert_eq!(Token::try_from(uq::ImmediateHex(String::from("63*6"))).unwrap_err(), AssemblerError::HexParseError(String::from("0x63*6")));
}

#[test]
fn tokenize_pass1() {
    assert_eq!(tokenize::tokenize_pass1(ASM.to_string()).unwrap(), vec![
        Comment,
        Word(String::from("MOV")), Word(String::from("%ax")), Word(String::from("6")),
        Word(String::from("INC")), Word(String::from("%cx")),
        Word(String::from("MOV")), Word(String::from("$0x5009")), Word(String::from("%bx")), Comment,
        Blank,
        Word(String::from("_test:")),
            Word(String::from("JMP")), Word(String::from("_test")),
        Word(String::from("HLT")),
    ]);
}

#[test]
fn tokenize_pass2() {
    let pass1 = tokenize::tokenize_pass1(ASM.to_string()).unwrap();

    assert_eq!(tokenize::tokenize_pass2(pass1).unwrap(), vec![
        Comment,
        Unqualified(uq::Instruction(String::from("MOV"))), Unqualified(uq::Register(String::from("ax"))), Unqualified(uq::Immediate(String::from("6"))),
        Unqualified(uq::Instruction(String::from("INC"))), Unqualified(uq::Register(String::from("cx"))),
        Unqualified(uq::Instruction(String::from("MOV"))), Unqualified(uq::Address(String::from("5009"))), Unqualified(uq::Register(String::from("bx"))), Comment,
        Blank,
        Unqualified(uq::NewLabel(String::from("test"))),
            Unqualified(uq::Instruction(String::from("JMP"))), Unqualified(uq::Label(String::from("test"))),
        Unqualified(uq::Instruction(String::from("HLT"))),
    ]);
}

#[test]
fn tokenize_pass3() {
    let pass1 = tokenize::tokenize_pass1(ASM.to_string()).unwrap();
    let pass2 = tokenize::tokenize_pass2(pass1).unwrap();

    assert_eq!(tokenize::tokenize_pass3(pass2).unwrap(), vec![
        Comment,
        Instruction(IS::MOV), Operand(Box::new(Register(0))), Operand(Box::new(Immediate(6.into()))),
        Instruction(IS::INC), Operand(Box::new(Register(2))),
        Instruction(IS::MOV), Operand(Box::new(Address(0x5009.into()))), Operand(Box::new(Register(1))), Comment,
        Blank,
        NewLabel(0x4C),
            Instruction(IS::JMP), Operand(Box::new(Label(0x4C))),
        Instruction(IS::HLT),
    ]);
}

#[test]
fn tokenize_pass4() {
    let pass1 = tokenize::tokenize_pass1(ASM.to_string()).unwrap();
    let pass2 = tokenize::tokenize_pass2(pass1).unwrap();
    let pass3 = tokenize::tokenize_pass3(pass2).unwrap();

    assert_eq!(tokenize::tokenize_pass4(pass3).unwrap(), vec![
        Comment,
        Op(Box::new(Instruction(IS::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Register(0)))), Box::new(Operand(Box::new(Immediate(6.into()))))))),
        Op(Box::new(Instruction(IS::INC)), Box::new(Operands1(Box::new(Operand(Box::new(Register(2))))))),
        Op(Box::new(Instruction(IS::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Address(0x5009.into())))), Box::new(Operand(Box::new(Register(1))))))), Comment,
        Blank,
        NewLabel(0x4C),
            Op(Box::new(Instruction(IS::JMP)), Box::new(Operands1(Box::new(Operand(Box::new(Label(0x4C))))))),
        Op(Box::new(Instruction(IS::HLT)), Box::new(Operands0)),
    ]);
}

#[test]
fn tokenize_pass4_fail() {
    assert_eq!(
        tokenize::tokenize_pass4(vec![Instruction(IS::MOV), Operand(Box::new(Register(0))), Operand(Box::new(Register(0))), Operand(Box::new(Register(0)))]).unwrap_err(),
        AssemblerError::SyntaxError(Operand(Box::new(Register(0))))
    );
    assert_eq!(
        tokenize::tokenize_pass4(vec![Instruction(IS::MOV), Operand(Box::new(Register(0))), Instruction(IS::MOV)]).unwrap_err(),
        AssemblerError::NotAnOperand(Instruction(IS::MOV))
    );
}

#[test]
fn tokenize() {
    assert_eq!(tokenize::tokenize(ASM.to_string()).unwrap(), vec![
        Comment,
        Op(Box::new(Instruction(IS::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Register(0)))), Box::new(Operand(Box::new(Immediate(6.into()))))))),
        Op(Box::new(Instruction(IS::INC)), Box::new(Operands1(Box::new(Operand(Box::new(Register(2))))))),
        Op(Box::new(Instruction(IS::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Address(0x5009.into())))), Box::new(Operand(Box::new(Register(1))))))), Comment,
        Blank,
        NewLabel(0x4C),
            Op(Box::new(Instruction(IS::JMP)), Box::new(Operands1(Box::new(Operand(Box::new(Label(0x4C))))))),
        Op(Box::new(Instruction(IS::HLT)), Box::new(Operands0)),
    ]);
}

#[test]
fn assemble_pass1() {
    let tokens = vec![
        Comment,
        Op(Box::new(Instruction(IS::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Register(0)))), Box::new(Operand(Box::new(Immediate(6.into()))))))),
        Op(Box::new(Instruction(IS::INC)), Box::new(Operands1(Box::new(Operand(Box::new(Register(2))))))),
        Op(Box::new(Instruction(IS::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Address(0x5009.into())))), Box::new(Operand(Box::new(Register(1))))))), Comment,
        Blank,
        NewLabel(0x4C),
            Op(Box::new(Instruction(IS::JMP)), Box::new(Operands1(Box::new(Operand(Box::new(Label(0x4C))))))),
        Op(Box::new(Instruction(IS::HLT)), Box::new(Operands0)),
    ];

    assert_eq!(super::assemble_pass1(tokens).unwrap(), vec![
        Line::Comment,
        Line::Call(IC::try_new(IS::MOV, Arg::Reg(0),      Arg::Imm(6.into())).unwrap()),
        Line::Call(IC::try_new(IS::INC, Arg::Reg(2), Arg::None).unwrap()),
        Line::Call(IC::try_new(IS::MOV, Arg::Adr(0x5009.into()), Arg::Reg(1)).unwrap()), Line::Comment,
        Line::Blank,
        Line::Label(0x4C),
            Line::Call(IC::try_new(IS::JMP, Arg::Lbl(0x4C), Arg::None).unwrap()),
        Line::Call(IC::try_new(IS::HLT, Arg::None, Arg::None).unwrap()),
    ]);
}

#[test]
fn assemble_pass2() {
    let lines = vec![
        Line::Comment,
        Line::Call(IC::try_new(IS::MOV, Arg::Reg(0),      Arg::Imm(6.into())).unwrap()),
        Line::Call(IC::try_new(IS::INC, Arg::Reg(2), Arg::None).unwrap()),
        Line::Call(IC::try_new(IS::MOV, Arg::Adr(0x5009.into()), Arg::Reg(1)).unwrap()), Line::Comment,
        Line::Blank,
        Line::Label(0x4C),
            Line::Call(IC::try_new(IS::JMP, Arg::Lbl(0x4C), Arg::None).unwrap()),
        Line::Call(IC::try_new(IS::HLT, Arg::None, Arg::None).unwrap()),
    ];

    assert_eq!(super::assemble_pass2(lines), (
        HashMap::from([(0x4C, 13)]),
        vec![
            Line::Comment,
            Line::Call(IC::try_new(IS::MOV, Arg::Reg(0),      Arg::Imm(6.into())).unwrap()),
            Line::Call(IC::try_new(IS::INC, Arg::Reg(2), Arg::None).unwrap()),
            Line::Call(IC::try_new(IS::MOV, Arg::Adr(0x5009.into()), Arg::Reg(1)).unwrap()), Line::Comment,
            Line::Blank,
            Line::Label(0x4C),
                Line::Call(IC::try_new(IS::JMP, Arg::Lbl(0x4C), Arg::None).unwrap()),
            Line::Call(IC::try_new(IS::HLT, Arg::None, Arg::None).unwrap()),
        ]
    ));
}

#[test]
fn assemble_pass3() {
    let labels = HashMap::from([(0x4C, 13)]);
    let lines = vec![
        Line::Comment,
        Line::Call(IC::try_new(IS::MOV, Arg::Reg(0),      Arg::Imm(6.into())).unwrap()),
        Line::Call(IC::try_new(IS::INC, Arg::Reg(2), Arg::None).unwrap()),
        Line::Call(IC::try_new(IS::MOV, Arg::Adr(0x5009.into()), Arg::Reg(1)).unwrap()), Line::Comment,
        Line::Blank,
        Line::Label(0x4C),
            Line::Call(IC::try_new(IS::JMP, Arg::Lbl(0x4C), Arg::None).unwrap()),
        Line::Call(IC::try_new(IS::HLT, Arg::None, Arg::None).unwrap()),
    ];

    assert_eq!(super::assemble_pass3((labels, lines)).unwrap(), vec![
        0x13, 0b0001_0011, 0x0, 0x06, 0x0,
        0x02, 0b0001_0000, 0x2,
        0x13, 0b0010_0001, 0x09, 0x50, 0x1,
        0x14, 0b0011_0000, 13, 0x00,
        0x01, 0b0000_0000,
    ])
}

#[test]
fn assemble() {
    assert_eq!(super::assemble(ASM.to_string()).unwrap(), vec![
        0x13, 0b0001_0011, 0x0, 0x06, 0x0,
        0x02, 0b0001_0000, 0x2,
        0x13, 0b0010_0001, 0x09, 0x50, 0x1,
        0x14, 0b0011_0000, 13, 0x00,
        0x01, 0b0000_0000,
    ]);
}