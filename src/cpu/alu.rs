use super::Cpu;
use crate::bus::Bus;
use crate::registers::{Flag, Reg8, Reg16};

impl Cpu {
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
    pub(super) fn inc_r8(&mut self, reg: Reg8) -> u8 {
        let value = self.registers.get(reg);
        let result = self.inc(value);
        self.registers.set(reg, result);
        4
    }
    pub(super) fn inc_r16(&mut self, reg: Reg16) -> u8 {
        let value = self.registers.get16(reg);
        let result = value.wrapping_add(1);
        self.registers.set16(reg, result);
        8
    }
    pub(super) fn inc_hl(&mut self, bus: &mut Bus) -> u8 {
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
    pub(super) fn dec_r8(&mut self, reg: Reg8) -> u8 {
        let value = self.registers.get(reg);
        let result = self.dec(value);
        self.registers.set(reg, result);
        4
    }
    pub(super) fn dec_r16(&mut self, reg: Reg16) -> u8 {
        let value = self.registers.get(reg);
        let result = value.wrapping_sub(1);
        self.registers.set16(reg, result);
        8
    }
    pub(super) fn dec_hl(&mut self, bus: &mut Bus) -> u8 {
        let addr = self.registers.get16(Reg16::HL);
        let value = bus.read(addr);
        let value = self.dec(value);
        bus.write(addr, value);
        12
    }
    fn add(&mut self, lhs: u8, rhs: u8) -> u8 {
        let low_lhs = lhs & 0x0F;
        let low_rhs = rhs & 0x0F;

        let sum = low_lhs + low_rhs;
        let hc = sum > 0x0F;
        let (result, carry) = lhs.overflowing_add(rhs);
        self.registers.set_flag(Flag::Z, result == 0);
        self.registers.set_flag(Flag::N, false);
        self.registers.set_flag(Flag::H, hc);
        self.registers.set_flag(Flag::C, carry);
        result
    }
    pub(super) fn add_a_r8(&mut self, reg: Reg8) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.registers.get(reg);
        let result = self.add(lhs, rhs);
        self.registers.set(Reg8::A, result);
        4
    }
}
