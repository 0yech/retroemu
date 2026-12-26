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
    pub(super) fn ld_r16mem_a(&mut self, bus: &mut Bus, reg: Reg16) -> u8 {
        let a = self.registers.get(Reg8::A);
        let addr = self.registers.get16(reg);
        bus.write(addr, a);
        8
    }
    pub(super) fn ld_a_r16mem(&mut self, bus: &Bus, reg: Reg16) -> u8 {
        let addr = self.registers.get16(reg);
        let value = bus.read(addr);
        self.registers.set(Reg8::A, value);
        8
    }
    // Load/Write HL ptr's value into A then inc/dec
    pub(super) fn ld_hli_a(&mut self, bus: &mut Bus) -> u8 {
        self.ld_r16mem_a(bus, Reg16::HL);
        self.inc_r16(Reg16::HL);
        8
    }
    pub(super) fn ld_hld_a(&mut self, bus: &mut Bus) -> u8 {
        self.ld_r16mem_a(bus, Reg16::HL);
        self.dec_r16(Reg16::HL);
        8
    }
    pub(super) fn ld_a_hli(&mut self, bus: &mut Bus) -> u8 {
        self.ld_a_r16mem(bus, Reg16::HL);
        self.inc_r16(Reg16::HL);
        8
    }
    pub(super) fn ld_a_hld(&mut self, bus: &mut Bus) -> u8 {
        self.ld_a_r16mem(bus, Reg16::HL);
        self.dec_r16(Reg16::HL);
        8
    }
}
