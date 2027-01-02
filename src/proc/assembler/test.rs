
use std::collections::HashMap;

use super::tokenize::{self, Token::{self, *}, UnqualifiedToken as uq};
use crate::{error::AssemblerError, values::Arg};
use crate::{proc::{InstructionCall as IC, assembler::Line}};
use crate::proc::IS as IS;

const ASM: &'static str = "_start:
    ; This is a test comment
    MOV %ax 6
    INC %cx
    MOV $0x5009 $%bx ; test
    ADD +%dx -5
    PUSH \"mrrrp mrraow~\" ; :3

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

    assert_eq!(uq::try_from(String::from("\"mrrrp~\"")).unwrap(), uq::String(String::from("mrrrp~")));
    assert_eq!(uq::try_from(String::from("\"mrrrp meow~\"")).unwrap(), uq::String(String::from("mrrrp meow~")));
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
        Word(String::from("_start:")), Newline,
        Comment, Newline,
        Word(String::from("MOV")), Word(String::from("%ax")), Word(String::from("6")), Newline,
        Word(String::from("INC")), Word(String::from("%cx")), Newline,
        Word(String::from("MOV")), Word(String::from("$0x5009")), Word(String::from("$%bx")), Comment, Newline,
        Word(String::from("ADD")), Word(String::from("+%dx")), Word(String::from("-5")), Newline,
        Word(String::from("PUSH")), Word(String::from("\"mrrrp mrraow~\"")), Comment, Newline,
        Newline,
        Word(String::from("_test:")), Newline,
            Word(String::from("JMP")), Word(String::from("_test")), Newline,
        Word(String::from("HLT")), Newline,
    ]);
}

#[test]
fn tokenize_pass2() {
    let pass1 = tokenize::tokenize_pass1(ASM.to_string()).unwrap();

    assert_eq!(tokenize::tokenize_pass2(pass1).unwrap(), vec![
        Unqualified(uq::NewLabel(String::from("start"))), Newline,
        Comment, Newline,
        Unqualified(uq::Instruction(String::from("MOV"))), Unqualified(uq::Register(String::from("ax"))), Unqualified(uq::Immediate(String::from("6"))), Newline,
        Unqualified(uq::Instruction(String::from("INC"))), Unqualified(uq::Register(String::from("cx"))), Newline,
        Unqualified(uq::Instruction(String::from("MOV"))), Unqualified(uq::Address(String::from("5009"))), Unqualified(uq::RegisterAddress(String::from("bx"))), Comment, Newline,
        Unqualified(uq::Instruction(String::from("ADD"))), Unqualified(uq::SignedRegister(String::from("dx"))), Unqualified(uq::SignedImmediate(String::from("-5"))), Newline,
        Unqualified(uq::Instruction(String::from("PUSH"))), Unqualified(uq::String(String::from("mrrrp mrraow~"))), Comment, Newline,
        Newline,
        Unqualified(uq::NewLabel(String::from("test"))), Newline,
            Unqualified(uq::Instruction(String::from("JMP"))), Unqualified(uq::Label(String::from("test"))), Newline,
        Unqualified(uq::Instruction(String::from("HLT"))), Newline,
    ]);
}

#[test]
fn tokenize_pass3() {
    let pass1 = tokenize::tokenize_pass1(ASM.to_string()).unwrap();
    let pass2 = tokenize::tokenize_pass2(pass1).unwrap();

    assert_eq!(tokenize::tokenize_pass3(pass2).unwrap(), vec![
        NewLabel(0x0000000000000000), Newline,
        Comment, Newline,
        Instruction(IS::MOV), Operand(Box::new(Register(0))), Operand(Box::new(Immediate(6.into()))), Newline,
        Instruction(IS::INC), Operand(Box::new(Register(2))), Newline,
        Instruction(IS::MOV), Operand(Box::new(Address(0x5009.into()))), Operand(Box::new(RegisterAddress(1))), Comment, Newline,
        Instruction(IS::ADD), Operand(Box::new(SignedRegister(3))), Operand(Box::new(SignedImmediate((-5i16).into()))), Newline,
        Instruction(IS::PUSH), Operand(Box::new(Str(String::from("mrrrp mrraow~")))), Comment, Newline,
        Newline,
        NewLabel(0xC7DEDB4632EEC24C), Newline,
            Instruction(IS::JMP), Operand(Box::new(Label(0xC7DEDB4632EEC24C))), Newline,
        Instruction(IS::HLT), Newline,
    ]);
}

#[test]
fn tokenize_pass4() {
    let pass1 = tokenize::tokenize_pass1(ASM.to_string()).unwrap();
    let pass2 = tokenize::tokenize_pass2(pass1).unwrap();
    let pass3 = tokenize::tokenize_pass3(pass2).unwrap();

    assert_eq!(tokenize::tokenize_pass4(pass3).unwrap(), vec![
        NewLabel(0x0000000000000000), Newline,
        Comment, Newline,
        Op(Box::new(Instruction(IS::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Register(0)))), Box::new(Operand(Box::new(Immediate(6.into()))))))), Newline,
        Op(Box::new(Instruction(IS::INC)), Box::new(Operands1(Box::new(Operand(Box::new(Register(2))))))), Newline,
        Op(Box::new(Instruction(IS::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Address(0x5009.into())))), Box::new(Operand(Box::new(RegisterAddress(1))))))), Comment, Newline,
        Op(Box::new(Instruction(IS::ADD)), Box::new(Operands2(Box::new(Operand(Box::new(SignedRegister(3)))), Box::new(Operand(Box::new(SignedImmediate((-5i16).into()))))))),  Newline,
        Op(Box::new(Instruction(IS::PUSH)), Box::new(Operands1(Box::new(Operand(Box::new(Str(String::from("mrrrp mrraow~")))))))), Comment, Newline,
        Newline,
        NewLabel(0xC7DEDB4632EEC24C), Newline,
            Op(Box::new(Instruction(IS::JMP)), Box::new(Operands1(Box::new(Operand(Box::new(Label(0xC7DEDB4632EEC24C))))))), Newline,
        Op(Box::new(Instruction(IS::HLT)), Box::new(Operands0)), Newline,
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
        NewLabel(0x0000000000000000), Newline,
        Comment, Newline,
        Op(Box::new(Instruction(IS::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Register(0)))), Box::new(Operand(Box::new(Immediate(6.into()))))))), Newline,
        Op(Box::new(Instruction(IS::INC)), Box::new(Operands1(Box::new(Operand(Box::new(Register(2))))))), Newline,
        Op(Box::new(Instruction(IS::MOV)), Box::new(Operands2(Box::new(Operand(Box::new(Address(0x5009.into())))), Box::new(Operand(Box::new(RegisterAddress(1))))))), Comment, Newline,
        Op(Box::new(Instruction(IS::ADD)), Box::new(Operands2(Box::new(Operand(Box::new(SignedRegister(3)))), Box::new(Operand(Box::new(SignedImmediate((-5i16).into()))))))),  Newline,
        Op(Box::new(Instruction(IS::PUSH)), Box::new(Operands1(Box::new(Operand(Box::new(Str(String::from("mrrrp mrraow~")))))))), Comment, Newline,
        Newline,
        NewLabel(0xC7DEDB4632EEC24C), Newline,
            Op(Box::new(Instruction(IS::JMP)), Box::new(Operands1(Box::new(Operand(Box::new(Label(0xC7DEDB4632EEC24C))))))), Newline,
        Op(Box::new(Instruction(IS::HLT)), Box::new(Operands0)), Newline,
    ]);
}

#[test]
fn assemble_pass1() {
    let tokens = tokenize::tokenize(ASM.to_string()).unwrap();

    assert_eq!(super::assemble_pass1(tokens).unwrap(), vec![
        Line::Label(0x0000000000000000),
        Line::Comment,
        Line::Call(IC::try_new(IS::MOV,  Arg::Reg(0),                          Arg::Imm(6.into())).unwrap()),
        Line::Call(IC::try_new(IS::INC,  Arg::Reg(2),                          Arg::None).unwrap()),
        Line::Call(IC::try_new(IS::MOV,  Arg::Addr(0x5009.into()),             Arg::RegAddr(1)).unwrap()),
        Line::Call(IC::try_new(IS::ADD,  Arg::RegI(3),                         Arg::ImmI((-5i16).into())).unwrap()),
        Line::Call(IC::try_new(IS::PUSH, Arg::String(String::from("mrrrp mrraow~")), Arg::None).unwrap()),
        Line::Blank,
        Line::Label(0xC7DEDB4632EEC24C),
            Line::Call(IC::try_new(IS::JMP, Arg::Lbl(0xC7DEDB4632EEC24C), Arg::None).unwrap()),
        Line::Call(IC::try_new(IS::HLT, Arg::None, Arg::None).unwrap()),
    ]);
}

#[test]
fn assemble_pass2() {
    let tokens = tokenize::tokenize(ASM.to_string()).unwrap();
    let pass1 = super::assemble_pass1(tokens).unwrap();

    assert_eq!(super::assemble_pass2(pass1).unwrap(), (
        HashMap::from([(0x0000000000000000, 4), (0xC7DEDB4632EEC24C, 38)]),
        vec![
            Line::Call(IC::try_new(IS::JMP, Arg::Lbl(0x0000000000000000), Arg::None).unwrap()),
            Line::Label(0x0000000000000000),
            Line::Comment,
            Line::Call(IC::try_new(IS::MOV,  Arg::Reg(0),              Arg::Imm(6.into())).unwrap()),
            Line::Call(IC::try_new(IS::INC,  Arg::Reg(2),              Arg::None).unwrap()),
            Line::Call(IC::try_new(IS::MOV,  Arg::Addr(0x5009.into()), Arg::RegAddr(1)).unwrap()),
            Line::Call(IC::try_new(IS::ADD,  Arg::RegI(3),             Arg::ImmI((-5i16).into())).unwrap()),
            Line::Call(IC::try_new(IS::PUSH, Arg::String(String::from("mrrrp mrraow~")), Arg::None).unwrap()),
            Line::Blank,
            Line::Label(0xC7DEDB4632EEC24C),
                Line::Call(IC::try_new(IS::JMP, Arg::Lbl(0xC7DEDB4632EEC24C), Arg::None).unwrap()),
            Line::Call(IC::try_new(IS::HLT, Arg::None, Arg::None).unwrap()),
        ]
    ));
}

#[test]
fn assemble_pass3() {
    let tokens = tokenize::tokenize(ASM.to_string()).unwrap();
    let pass1 = super::assemble_pass1(tokens).unwrap();
    let pass2 = super::assemble_pass2(pass1).unwrap();


    assert_eq!(super::assemble_pass3(pass2).unwrap(), vec![
        0x20, 0b0011_0000, 0x04, 0x00,       // %ip=4;  JMP _start
        // _start:
        0x01, 0b0001_0011, 0x_0, 0x06, 0x00, // %ip=9;  MOV %ax 6
        0x16, 0b0001_0000, 0x_2,             // %ip=12; INC %cx
        0x01, 0b0010_0100, 0x09, 0x50, 0x_1, // %ip=17; MOV $0x5009 %bx
        0x10, 0b0101_0110, 0x_3, 0xFB, 0xFF, // %ip=22; ADD +%dx -15
        0x02, 0b0111_0000, b'm', b'r', b'r', b'r', b'p', b' ', b'm', b'r', b'r', b'a', b'o', b'w', b'~', b'\0', // %ip=38; PUSH "mrrrp mrraow~"
        // _test:
        0x20, 0b0011_0000, 38, 0,            // %ip=42; JMP _test
        0xFF, 0b0000_0000,                   // %ip=44; HLT
    ])
}

#[test]
fn assemble() {
    assert_eq!(super::assemble(&ASM.to_string()).unwrap(), vec![
        0x20, 0b0011_0000, 0x04, 0x00,       // %ip=4;  JMP _start
        // _start:
        0x01, 0b0001_0011, 0x_0, 0x06, 0x00, // %ip=9;  MOV %ax 6
        0x16, 0b0001_0000, 0x_2,             // %ip=12; INC %cx
        0x01, 0b0010_0100, 0x09, 0x50, 0x_1, // %ip=17; MOV $0x5009 %bx
        0x10, 0b0101_0110, 0x_3, 0xFB, 0xFF, // %ip=22; ADD +%dx -15
        0x02, 0b0111_0000, b'm', b'r', b'r', b'r', b'p', b' ', b'm', b'r', b'r', b'a', b'o', b'w', b'~', b'\0', // %ip=38; PUSH "mrrrp mrraow~"
        // _test:
        0x20, 0b0011_0000, 38, 0,            // %ip=42 JMP _test
        0xFF, 0b0000_0000,                   // %ip=44; HLT
    ]);
}