use crate::registers::{Registers, Reg8, Reg16, Flag};
use crate::bus::Bus;

pub struct Cpu {
    registers: Registers,
}

impl Cpu {
    pub fn new() -> Self {
        Self {
            registers: Registers::new(),
        }
    }
    pub fn fetch(&mut self, bus: &Bus) -> u8 {
        let ret = bus.read(self.registers.get_pc());
        self.registers.increment_pc();
        ret
    }
    fn fetch16(&mut self, bus: &Bus) -> u16 {
        let lsb = self.fetch(bus);
        let msb = self.fetch(bus);
        let value = ((msb as u16) << 8) | lsb as u16;
        value
    }
    pub fn get_registers(&self) -> &Registers {
        &self.registers
    }
    fn inc(&mut self, value: u8) -> u8 {
        let hc = (value & 0b0000_1111) == 0b0000_1111;
        let result = value.wrapping_add(1);
        // handle Z (zero)
        self.registers.set_flag(Flag::Z, result == 0);
        // set N to false
        self.registers.set_flag(Flag::N, false);
        // handle half carry
        self.registers.set_flag(Flag::H, hc);
        result
    }
    fn inc_r8(&mut self, reg: Reg8) -> u8 {
        let value = self.registers.get(reg);
        let result = self.inc(value);
        self.registers.set(reg, result);
        4
    }
    fn inc_hl(&mut self, bus: &mut Bus) -> u8 {
        let addr = self.registers.get16(Reg16::HL);
        let value = bus.read(addr);
        let value = self.inc(value);
        bus.write(addr, value);
        12
    }
    fn dec(&mut self, value: u8) -> u8 {
        let hc = (value & 0b0000_1111) == 0;
        let result = value.wrapping_sub(1);
        self.registers.set_flag(Flag::Z, result == 0);
        self.registers.set_flag(Flag::N, true);
        self.registers.set_flag(Flag::H, hc);
        result
    }
    fn dec_r8(&mut self, reg: Reg8) -> u8 {
        let value = self.registers.get(reg);
        let result = self.dec(value);
        self.registers.set(reg, result);
        4
    }
    fn dec_hl(&mut self, bus: &mut Bus) -> u8 {
        let addr = self.registers.get16(Reg16::HL);
        let value = bus.read(addr);
        let value = self.dec(value);
        bus.write(addr, value);
        12
    }
    fn ld_r8_n8(&mut self, bus: &Bus, reg: Reg8) -> u8 {
        let value = self.fetch(bus);
        self.registers.set(reg, value);
        8
    }
    fn ld_r16_n16(&mut self, bus: &Bus, reg: Reg16) -> u8 {
        let value = self.fetch16(bus);
        self.registers.set16(reg, value);
        12
    }
    fn ld_r8_r8(&mut self, dst: Reg8, src: Reg8) -> u8 {
        let value = self.registers.get(src);
        self.registers.set(dst, value);
        4
    }
    fn ld_r8_hl(&mut self, bus: &Bus, dst: Reg8) -> u8 {
        let value = bus.read(self.registers.get16(Reg16::HL));
        self.registers.set(dst, value);
        8
    }
    fn ld_hl_r8(&mut self, bus: &mut Bus, src: Reg8) -> u8 {
        let addr = self.registers.get16(Reg16::HL);
        let value = self.registers.get(src);
        bus.write(addr, value);
        8
    }
    fn ld_hl_n8(&mut self, bus: &mut Bus) -> u8 {
        let addr = self.registers.get16(Reg16::HL);
        let value = self.fetch(bus);
        bus.write(addr, value);
        12
    }
    pub fn step(&mut self, bus: &mut Bus) -> u8 {
        let opcode = self.fetch(bus);

        match opcode {
            0x00 => 4,
            0x01 => self.ld_r16_n16(bus, Reg16::BC), // LD BC, n16
            0x04 => self.inc_r8(Reg8::B),
            0x05 => self.dec_r8(Reg8::B),
            0x06 => self.ld_r8_n8(bus, Reg8::B),
            0x0C => self.inc_r8(Reg8::C),
            0x0D => self.dec_r8(Reg8::C),
            0x0E => self.ld_r8_n8(bus, Reg8::C),
            0x11 => self.ld_r16_n16(bus, Reg16::DE), // LD DE, n16
            0x14 => self.inc_r8(Reg8::D),
            0x15 => self.dec_r8(Reg8::D),
            0x16 => self.ld_r8_n8(bus, Reg8::D),
            0x1C => self.inc_r8(Reg8::E),
            0x1D => self.dec_r8(Reg8::E),
            0x1E => self.ld_r8_n8(bus, Reg8::E),
            0x21 => self.ld_r16_n16(bus, Reg16::HL), // LD HL, n16
            0x24 => self.inc_r8(Reg8::H),
            0x25 => self.dec_r8(Reg8::H),
            0x26 => self.ld_r8_n8(bus, Reg8::H),
            0x2C => self.inc_r8(Reg8::L),
            0x2D => self.dec_r8(Reg8::L),
            0x2E => self.ld_r8_n8(bus, Reg8::L),
            0x31 => self.ld_r16_n16(bus, Reg16::SP), // LD SP, n16
            0x34 => self.inc_hl(bus),
            0x35 => self.dec_hl(bus),
            0x36 => self.ld_hl_n8(bus),
            0x3C => self.inc_r8(Reg8::A),
            0x3D => self.dec_r8(Reg8::A),
            0x3E => self.ld_r8_n8(bus, Reg8::A),
            0x40..=0x7F => {
                let src = opcode & 0b0000_0111;
                let dst = (opcode >> 3) & 0b0000_0111;
                if src == 6 && dst == 6{
                    panic!("not impl")
                } else if src == 6 {
                    self.ld_r8_hl(bus, Reg8::from_id(dst))
                } else if dst == 6 {
                    self.ld_hl_r8(bus, Reg8::from_id(src))
                } else {
                    let src = Reg8::from_id(src);
                    let dst = Reg8::from_id(dst);
                    self.ld_r8_r8(dst, src)
                }
            },
            _ => panic!("not impl"),
        }
    }
}

#[cfg(test)]
mod tests {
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
}
