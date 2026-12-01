use super::Cpu;
use crate::bus::Bus;
use crate::registers::{Flag, Reg8, Reg16};

impl Cpu {
    pub(super) fn inc(&mut self, value: u8) -> u8 {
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
    pub(super) fn inc_hl(&mut self, bus: &mut Bus) -> u8 {
        let addr = self.registers.get16(Reg16::HL);
        let value = bus.read(addr);
        let value = self.inc(value);
        bus.write(addr, value);
        12
    }
    pub(super) fn dec(&mut self, value: u8) -> u8 {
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
    pub(super) fn dec_hl(&mut self, bus: &mut Bus) -> u8 {
        let addr = self.registers.get16(Reg16::HL);
        let value = bus.read(addr);
        let value = self.dec(value);
        bus.write(addr, value);
        12
    }
}
