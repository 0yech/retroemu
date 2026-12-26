use super::*;

#[test]
fn test_inc() {
    let mut cpu = Cpu::new();

    assert_eq!(cpu.inc(0x0F), 0x10);
}

#[test]
fn test_ld_inc() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x06); // LD B, n8
    bus.write(0x0001, 0xFF); // value
    bus.write(0x0002, 0x04); // INC B

    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 4);

    let reg = cpu.get_registers();
    assert_eq!(reg.get(Reg8::B), 0x00); // wrap, inc 0xFF becomes 0x00
    assert_eq!(reg.get_flag(Flag::Z), true); // is z true ? (is 0 ?)

    assert_eq!(reg.get_flag(Flag::N), false); // not a substract
    assert_eq!(reg.get_flag(Flag::H), true); // has half carry
    assert_eq!(reg.get_flag(Flag::C), false); // false for now
    assert_eq!(reg.get_pc(), 0x0003); // 3
}

#[test]
fn test_dec() {
    let mut cpu = Cpu::new();

    assert_eq!(cpu.dec(0x10), 0x0F);
}

#[test]
fn test_ld_r8() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x06);
    bus.write(0x0001, 0x42);
    bus.write(0x0002, 0x78);
    bus.write(0x0003, 0x4F);

    cpu.step(&mut bus);
    cpu.step(&mut bus);
    cpu.step(&mut bus);
    let reg = cpu.get_registers();

    assert_eq!(reg.get(Reg8::A), 0x42);
    assert_eq!(reg.get(Reg8::B), 0x42);
    assert_eq!(reg.get(Reg8::C), 0x42);
}

#[test]
fn test_set16() {
    let mut reg = Registers::new();

    reg.set16(Reg16::HL, 0x1234);
    assert_eq!(reg.get16(Reg16::HL), 0x1234);

    reg.set16(Reg16::AF, 0xFFFF);
    assert_eq!(reg.get16(Reg16::AF), 0xFFF0);
}

#[test]
fn test_ld_hl() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x26);
    bus.write(0x0001, 0xC0);
    bus.write(0x0002, 0x2E);
    bus.write(0x0003, 0x42);
    bus.write(0x0004, 0x3E);
    bus.write(0x0005, 0xAb);
    bus.write(0x0006, 0x77);
    bus.write(0x0007, 0x46);

    cpu.step(&mut bus);
    cpu.step(&mut bus);
    cpu.step(&mut bus);
    cpu.step(&mut bus);
    cpu.step(&mut bus);

    let reg = cpu.get_registers();
    dbg!(reg);

    assert_eq!(reg.get16(Reg16::HL), 0xC042);
    assert_eq!(reg.get(Reg8::B), 0xAB);
    assert_eq!(bus.read(0xC042), 0xAB);
    assert_eq!(reg.get_pc(), 8);
}

#[test]
fn test_ld_r16_n16() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x21);
    bus.write(0x0001, 0x42);
    bus.write(0x0002, 0xC0);
    bus.write(0x0003, 0x36);
    bus.write(0x0004, 0xAB);

    cpu.step(&mut bus);
    cpu.step(&mut bus);

    let reg = cpu.get_registers();
    dbg!(reg);

    assert_eq!(reg.get16(Reg16::HL), 0xC042);
    assert_eq!(bus.read(0xC042), 0xAB);
    assert_eq!(reg.get_pc(), 5);
}

#[test]
fn test_add() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x3E); // LD A, n8
    bus.write(0x0001, 0xFF); // n8
    bus.write(0x0002, 0xC6); // ADD A, n8
    bus.write(0x0003, 0x01); // n8
    
    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 8);

    let reg = cpu.get_registers();
    
    assert_eq!(reg.get(Reg8::A), 0x00);
    assert_eq!(reg.get_flag(Flag::Z), true);
    assert_eq!(reg.get_flag(Flag::N), false);
    assert_eq!(reg.get_flag(Flag::H), true);
    assert_eq!(reg.get_flag(Flag::C), true);

    assert_eq!(reg.get_pc(), 4);
    dbg!(reg);
}

#[test]
fn test_adc() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x3E);
    bus.write(0x0001, 0xFF);
    bus.write(0x0002, 0xC6);
    bus.write(0x0003, 0x01);
    bus.write(0x0004, 0xCE);
    bus.write(0x0005, 0x05);

    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 8);

    let reg = cpu.get_registers();
    
    assert_eq!(reg.get(Reg8::A), 0x06);
    assert_eq!(reg.get_flag(Flag::Z), false);
    assert_eq!(reg.get_flag(Flag::N), false);
    assert_eq!(reg.get_flag(Flag::H), false);
    assert_eq!(reg.get_flag(Flag::C), false);

    assert_eq!(reg.get_pc(), 6);
    dbg!(reg);
}

#[test]
fn test_sub() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x3E); // LD A, n8
    bus.write(0x0001, 0x10); // value 16
    bus.write(0x0002, 0xD6); // SUB A, n8
    bus.write(0x0003, 0x01); // value 1

    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 8);

    let reg = cpu.get_registers();

    assert_eq!(reg.get(Reg8::A), 0x0F);
    assert_eq!(reg.get_flag(Flag::Z), false);
    assert_eq!(reg.get_flag(Flag::N), true);
    assert_eq!(reg.get_flag(Flag::H), true);
    assert_eq!(reg.get_flag(Flag::C), false);
}

#[test]
fn test_sbc() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x3E); // LD A, 0x00
    bus.write(0x0001, 0x00);
    bus.write(0x0002, 0xD6); // SUB A, 0x01
    bus.write(0x0003, 0x01);
    bus.write(0x0004, 0xDE); // SBC A, 0x0F
    bus.write(0x0005, 0x0F);

    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 8);

    let reg = cpu.get_registers();

    assert_eq!(reg.get(Reg8::A), 0xEF);
    assert_eq!(reg.get_flag(Flag::Z), false);
    assert_eq!(reg.get_flag(Flag::N), true);
    assert_eq!(reg.get_flag(Flag::H), true);
    assert_eq!(reg.get_flag(Flag::C), false);

    assert_eq!(reg.get_pc(), 6);
    dbg!(reg);
}

#[test]
fn test_and() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x3E); // LD A, 0xAC
    bus.write(0x0001, 0xAC);
    bus.write(0x0002, 0xE6); // AND A, 0x0F
    bus.write(0x0003, 0x0F);

    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 8);

    let reg = cpu.get_registers();

    assert_eq!(reg.get(Reg8::A), 0x0C);
    assert_eq!(reg.get_flag(Flag::Z), false);
    assert_eq!(reg.get_flag(Flag::N), false);
    assert_eq!(reg.get_flag(Flag::H), true);
    assert_eq!(reg.get_flag(Flag::C), false);

    assert_eq!(reg.get_pc(), 4);
    dbg!(reg);
}

#[test]
fn test_xor() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x3E); // LD A, 0xAC
    bus.write(0x0001, 0xAC);
    bus.write(0x0002, 0xAF); // XOR A, A

    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 4);

    let reg = cpu.get_registers();

    assert_eq!(reg.get(Reg8::A), 0x00);
    assert_eq!(reg.get_flag(Flag::Z), true);
    assert_eq!(reg.get_flag(Flag::N), false);
    assert_eq!(reg.get_flag(Flag::H), false);
    assert_eq!(reg.get_flag(Flag::C), false);

    assert_eq!(reg.get_pc(), 3);
    dbg!(reg);
}

#[test]
fn test_or() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x3E); // LD A, 0xAA
    bus.write(0x0001, 0xAA);
    bus.write(0x0002, 0xF6); // OR A, 0x55
    bus.write(0x0003, 0x55);

    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 8);

    let reg = cpu.get_registers();

    assert_eq!(reg.get(Reg8::A), 0xFF);
    assert_eq!(reg.get_flag(Flag::Z), false);
    assert_eq!(reg.get_flag(Flag::N), false);
    assert_eq!(reg.get_flag(Flag::H), false);
    assert_eq!(reg.get_flag(Flag::C), false);

    assert_eq!(reg.get_pc(), 4);
    dbg!(reg);
}

#[test]
fn test_cp() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x3E); // LD A, 0x42
    bus.write(0x0001, 0x42);
    bus.write(0x0002, 0xFE); // CP A, 0x42
    bus.write(0x0003, 0x42);

    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 8);

    let reg = cpu.get_registers();

    assert_eq!(reg.get(Reg8::A), 0x42);
    assert_eq!(reg.get_flag(Flag::Z), true);
    assert_eq!(reg.get_flag(Flag::N), true);
    assert_eq!(reg.get_flag(Flag::H), false);
    assert_eq!(reg.get_flag(Flag::C), false);

    assert_eq!(reg.get_pc(), 4);
    dbg!(reg);
}

#[test]
fn test_add_hl_r16() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x21); // LD HL, 0xFFFF
    bus.write(0x0001, 0xFF);
    bus.write(0x0002, 0xFF);
    bus.write(0x0003, 0x01); // LD BC, 0x0001
    bus.write(0x0004, 0x01);
    bus.write(0x0005, 0x00);
    bus.write(0x0006, 0x09); // ADD HL, BC

    assert_eq!(cpu.step(&mut bus), 12);
    assert_eq!(cpu.step(&mut bus), 12);
    assert_eq!(cpu.step(&mut bus), 8);

    let reg = cpu.get_registers();

    assert_eq!(reg.get16(Reg16::HL), 0x0000);
    assert_eq!(reg.get_flag(Flag::N), false);
    assert_eq!(reg.get_flag(Flag::H), true);
    assert_eq!(reg.get_flag(Flag::C), true);

    assert_eq!(reg.get_pc(), 7);
    dbg!(reg);
}

#[test]
fn test_add_sp() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x31); // LD SP, 0x0001
    bus.write(0x0001, 0x01);
    bus.write(0x0002, 0x00);
    bus.write(0x0003, 0xE8); // ADD SP, -1
    bus.write(0x0004, 0xFF);

    assert_eq!(cpu.step(&mut bus), 12);
    assert_eq!(cpu.step(&mut bus), 16);

    let reg = cpu.get_registers();

    assert_eq!(reg.get16(Reg16::SP), 0x0000);
    assert_eq!(reg.get_flag(Flag::Z), false);
    assert_eq!(reg.get_flag(Flag::N), false);
    assert_eq!(reg.get_flag(Flag::H), true);
    assert_eq!(reg.get_flag(Flag::C), true);

    assert_eq!(reg.get_pc(), 5);
    dbg!(reg);    
}

#[test]
fn test_ld_hl_sp_e8() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x31); // LD SP, 0x0001
    bus.write(0x0001, 0x01);
    bus.write(0x0002, 0x00);
    bus.write(0x0003, 0xF8); // LD HL, SP -1
    bus.write(0x0004, 0xFF);

    assert_eq!(cpu.step(&mut bus), 12);
    assert_eq!(cpu.step(&mut bus), 12);

    let reg = cpu.get_registers();

    assert_eq!(reg.get16(Reg16::HL), 0x0000);
    assert_eq!(reg.get16(Reg16::SP), 0x0001);
    assert_eq!(reg.get_flag(Flag::Z), false);
    assert_eq!(reg.get_flag(Flag::N), false);
    assert_eq!(reg.get_flag(Flag::H), true);
    assert_eq!(reg.get_flag(Flag::C), true);

    assert_eq!(reg.get_pc(), 5);
    dbg!(reg);
}

#[test]
fn test_daa() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x3E); // LD A, 0x09
    bus.write(0x0001, 0x09);
    bus.write(0x0002, 0xC6); // ADD A, 0x01
    bus.write(0x0003, 0x01);
    bus.write(0x0004, 0x27); // DAA

    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 4);

    let reg = cpu.get_registers();

    assert_eq!(reg.get_flag(Flag::Z), false);
    assert_eq!(reg.get_flag(Flag::N), false);
    assert_eq!(reg.get_flag(Flag::H), false);
    assert_eq!(reg.get_flag(Flag::C), false);

    assert_eq!(reg.get(Reg8::A), 0x10);
    assert_eq!(reg.get_pc(), 5);
    dbg!(reg);
}

#[test]
fn test_cpl() {

    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x3E); // LD A, 0xAC
    bus.write(0x0001, 0xAC);
    bus.write(0x0002, 0x2F); // CPL

    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 4);

    let reg = cpu.get_registers();

    assert_eq!(reg.get_flag(Flag::N), true);
    assert_eq!(reg.get_flag(Flag::H), true);
    assert_eq!(reg.get(Reg8::A), 0x53);
    assert_eq!(reg.get_pc(), 3);
    dbg!(reg);
}

#[test]
fn test_rlca() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x3E);
    bus.write(0x0001, 0x96);
    bus.write(0x0002, 0x07);

    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 4);

    let reg = cpu.get_registers();

    assert_eq!(reg.get_flag(Flag::Z), false);
    assert_eq!(reg.get_flag(Flag::H), false);
    assert_eq!(reg.get_flag(Flag::N), false);
    assert_eq!(reg.get_flag(Flag::C), true);
    assert_eq!(reg.get(Reg8::A), 0x2D);
    assert_eq!(reg.get_pc(), 3);
    dbg!(reg);
}

#[test]
fn test_rra() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x3E); // LD A, 0x01
    bus.write(0x0001, 0x01);
    bus.write(0x0002, 0x37); // SCF
    bus.write(0x0003, 0x1F); // RRA

    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 4);
    assert_eq!(cpu.step(&mut bus), 4);

    let reg = cpu.get_registers();

    assert_eq!(reg.get_flag(Flag::C), true);
    assert_eq!(reg.get(Reg8::A), 0x80);
    assert_eq!(reg.get_pc(), 4);
    dbg!(reg);
}

#[test]
fn ld_hl_inc_dec_a_test() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x21); // LD HL, 0xC000
    bus.write(0x0001, 0x00);
    bus.write(0x0002, 0xC0);
    bus.write(0x0003, 0x3E); // LD A, 0x42
    bus.write(0x0004, 0x42);
    bus.write(0x0005, 0x22); // LD (HL+), A - Write A to HL's address, then inc ptr
    bus.write(0x0006, 0x3E); // LD A, 0xAB
    bus.write(0x0007, 0xAB);
    bus.write(0x0008, 0x32); // LD (HL-), A - Write A to HL's addr, then dec
    bus.write(0x0009, 0x2A); // LD A, (HL+) - Load ptr's value, then inc/dec
    bus.write(0x000A, 0x3A); // LD A, (HL-)

    assert_eq!(cpu.step(&mut bus), 12);
    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 8);
    assert_eq!(cpu.step(&mut bus), 8);

    let reg = cpu.get_registers();
    // 0xC000 0x42
    // 0xC001 0xAB
    assert_eq!(reg.get(Reg8::A), 0xAB);
    assert_eq!(reg.get16(Reg16::HL), 0xC000);
    assert_eq!(reg.get_pc(), 11);
    dbg!(reg);
}
