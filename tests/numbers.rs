use computer::prelude::*;

#[test]
fn word_signed_n42() {
    let a = WordI::from(-42i16);
    assert_eq!(a.sign(), true);
    assert_eq!((a.high(), a.low()), (0b1111_1111, 0b1101_0110));
    assert_eq!(i16::from(a), -42);
}

#[test]
fn word_signed_0() {
    let a = WordI::from(0i16);
    assert_eq!(a.sign(), false);
    assert_eq!((a.high(), a.low()), (0, 0));
    assert_eq!(i16::from(a), 0);
}

#[test]
fn word_signed_min() {
    let a = WordI::from(i16::MIN);
    assert_eq!(a.sign(), true);
    assert_eq!((a.high(), a.low()), (0b1000_0000, 0b0000_0000));
    assert_eq!(i16::from(a), i16::MIN);
}

#[test]
fn word_signed_max() {
    let a = WordI::from(i16::MAX);
    assert_eq!(a.sign(), false);
    assert_eq!((a.high(), a.low()), (0b0111_1111, 0b1111_1111));
    assert_eq!(i16::from(a), i16::MAX);
}

#[test]
fn word_signed_42() {
    let a = WordU::from(42);
    assert_eq!((a.high(), a.low()), (0b0000_0000, 0b0010_1010));
    assert_eq!(u16::from(a), 42);
}

#[test]
fn word_unsigned_0() {
    let a = WordU::from(0u16);
    assert_eq!((a.high(), a.low()), (0, 0));
    assert_eq!(u16::from(a), 0);
}

#[test]
fn word_unsigned_min() {
    let a = WordU::from(u16::MIN);
    assert_eq!((a.high(), a.low()), (0b0000_0000, 0b0000_0000));
    assert_eq!(u16::from(a), u16::MIN);
}

#[test]
fn word_unsigned_max() {
    let a = WordU::from(u16::MAX);
    assert_eq!((a.high(), a.low()), (0b1111_1111, 0b1111_1111));
    assert_eq!(u16::from(a), u16::MAX);
}