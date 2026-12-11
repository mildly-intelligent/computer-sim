use computer::prelude::*;

#[test]
fn read_write_byte() {
    let mut ram = Ram::default();
    ram.store(0x0473, 0x37).unwrap();
    assert_eq!(ram.get(0x0473), Ok(0x37));
}

#[test]
fn read_write_word() {
    let mut ram = Ram::default();
    ram.store_word(0x0473, 0x3742.into()).unwrap();
    assert_eq!(ram.get(0x0473), Ok(0x42));
    assert_eq!(ram.get(0x0474), Ok(0x37));
    assert_eq!(ram.get_word(0x0473), Ok(0x3742));
}

#[test]
fn read_write_bytes() {
    let mut ram = Ram::default();
    ram.store_string(0x5436, "mraow~").unwrap();
    assert_eq!(ram.get_bytes(0x5436, 6), Ok(vec![0x6D, 0x72, 0x61, 0x6F, 0x77, 0x7E]))
}

#[test]
#[should_panic]
fn write_to_rom() {
    let mut ram = Ram::default();
    ram.store(0xD543, 0x00).unwrap();
}

#[test]
#[should_panic]
fn write_to_rom_boundary() {
    let mut ram = Ram::default();
    // First byte is at `$0xCFFF` but second is at `$0xD000` which is ROM
    ram.store_word(0xCFFF, 0x0000.into()).unwrap();
}

#[test]
#[should_panic]
fn read_write_only_memory() {
    let ram = Ram::default();
    ram.get_word(0x6044).unwrap();
}