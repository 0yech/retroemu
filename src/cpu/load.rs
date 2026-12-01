use super::Cpu;
use crate::bus::Bus;
use crate::registers::{Reg8, Reg16};

impl Cpu {
    pub(super) fn ld_r8_n8(&mut self, bus: &Bus, reg: Reg8) -> u8 {
        let value = self.fetch(bus);
        self.registers.set(reg, value);
        8
    }
    pub(super) fn ld_r16_n16(&mut self, bus: &Bus, reg: Reg16) -> u8 {
        let value = self.fetch16(bus);
        self.registers.set16(reg, value);
        12
    }
    pub(super) fn ld_r8_r8(&mut self, dst: Reg8, src: Reg8) -> u8 {
        let value = self.registers.get(src);
        self.registers.set(dst, value);
        4
    }
    pub(super) fn ld_r8_hl(&mut self, bus: &Bus, dst: Reg8) -> u8 {
        let value = bus.read(self.registers.get16(Reg16::HL));
        self.registers.set(dst, value);
        8
    }
    pub(super) fn ld_hl_r8(&mut self, bus: &mut Bus, src: Reg8) -> u8 {
        let addr = self.registers.get16(Reg16::HL);
        let value = self.registers.get(src);
        bus.write(addr, value);
        8
    }
    pub(super) fn ld_hl_n8(&mut self, bus: &mut Bus) -> u8 {
        let addr = self.registers.get16(Reg16::HL);
        let value = self.fetch(bus);
        bus.write(addr, value);
        12
    }
}
