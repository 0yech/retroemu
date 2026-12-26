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
    pub(super) fn dec_r16(&mut self, reg: Reg16) -> u8 {
        let value = self.registers.get16(reg);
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
    pub(super) fn add(&mut self, lhs: u8, rhs: u8) -> u8 {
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
    fn adc(&mut self, lhs: u8, rhs: u8) -> u8 {
        let carry = self.registers.get_flag(Flag::C) as u8;
        let low_lhs = lhs & 0x0F;
        let low_rhs = rhs & 0x0F;
        let sum = low_lhs + low_rhs + carry;
        let hc = sum > 0x0F;

        // fit possible overflow in u16 to detect carry
        let total = lhs as u16 + rhs as u16 + carry as u16;
        let carry_out = total > 0xFF;

        let result = total as u8;
        self.registers.set_flag(Flag::Z, result == 0);
        self.registers.set_flag(Flag::N, false);
        self.registers.set_flag(Flag::H, hc);
        self.registers.set_flag(Flag::C, carry_out);
        result
    }
    pub(super) fn adc_a_r8(&mut self, reg: Reg8) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.registers.get(reg);
        let result = self.adc(lhs, rhs);
        self.registers.set(Reg8::A, result);
        4
    }
    pub(super) fn adc_a_hl(&mut self, bus: &Bus) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = bus.read(self.registers.get16(Reg16::HL));
        let result = self.adc(lhs, rhs);
        self.registers.set(Reg8::A, result);
        8
    }
    pub(super) fn adc_a_n8(&mut self, bus: &Bus) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.fetch(bus);
        let result = self.adc(lhs, rhs);
        self.registers.set(Reg8::A, result);
        8
    }
    pub(super) fn add_a_r8(&mut self, reg: Reg8) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.registers.get(reg);
        let result = self.add(lhs, rhs);
        self.registers.set(Reg8::A, result);
        4
    }
    pub(super) fn add_a_n8(&mut self, bus: &Bus) -> u8 {
        let value = self.fetch(bus);
        let lhs = self.registers.get(Reg8::A);
        let result = self.add(lhs, value);
        self.registers.set(Reg8::A, result);
        8
    }
    pub(super) fn add_a_hl(&mut self, bus: &Bus) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = bus.read(self.registers.get16(Reg16::HL));
        let result = self.add(lhs, rhs);
        self.registers.set(Reg8::A, result);
        8
    }
    fn sub(&mut self, lhs: u8, rhs: u8) -> u8 {
        let low_lhs = lhs & 0x0F;
        let low_rhs = rhs & 0x0F;

        let hc = low_lhs < low_rhs;
        let (result, carry) = lhs.overflowing_sub(rhs);
        self.registers.set_flag(Flag::Z, result == 0);
        self.registers.set_flag(Flag::N, true);
        self.registers.set_flag(Flag::H, hc);
        self.registers.set_flag(Flag::C, carry);
        result
    }
    pub(super) fn sub_a_r8(&mut self, reg: Reg8) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.registers.get(reg);
        let result = self.sub(lhs, rhs);
        self.registers.set(Reg8::A, result);
        4
    }
    pub(super) fn sub_a_n8(&mut self, bus: &Bus) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.fetch(bus);
        let result = self.sub(lhs, rhs);
        self.registers.set(Reg8::A, result);
        8
    }
    pub(super) fn sub_a_hl(&mut self, bus: &Bus) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = bus.read(self.registers.get16(Reg16::HL));
        let result = self.sub(lhs, rhs);
        self.registers.set(Reg8::A, result);
        8
    }
    fn sbc(&mut self, lhs: u8, rhs: u8) -> u8 {
        let carry = self.registers.get_flag(Flag::C) as u8;
        let low_lhs = lhs & 0x0F;
        let low_rhs = rhs & 0x0F;
        let hc = low_lhs < (low_rhs + carry);
        let total = lhs as i16 - rhs as i16 - carry as i16;
        let carry_out = total < 0;
        let result = total as u8;

        self.registers.set_flag(Flag::Z, result == 0);
        self.registers.set_flag(Flag::N, true);
        self.registers.set_flag(Flag::H, hc);
        self.registers.set_flag(Flag::C, carry_out);
        result
    }
    pub(super) fn sbc_a_r8(&mut self, reg: Reg8) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.registers.get(reg);
        let result = self.sbc(lhs, rhs);
        self.registers.set(Reg8::A, result);
        4
    }
    pub(super) fn sbc_a_hl(&mut self, bus: &Bus) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = bus.read(self.registers.get16(Reg16::HL));
        let result = self.sbc(lhs, rhs);
        self.registers.set(Reg8::A, result);
        8
    }
    pub(super) fn sbc_a_n8(&mut self, bus: &Bus) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.fetch(bus);
        let result = self.sbc(lhs, rhs);
        self.registers.set(Reg8::A, result);
        8
    }
    fn and(&mut self, lhs: u8, rhs: u8) -> u8 {
        let result = lhs & rhs;
        self.registers.set_flag(Flag::Z, result == 0);
        self.registers.set_flag(Flag::N, false);
        self.registers.set_flag(Flag::H, true);
        self.registers.set_flag(Flag::C, false);
        result
    }
    pub(super) fn and_a_r8(&mut self, reg: Reg8) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.registers.get(reg);
        let result = self.and(lhs, rhs);
        self.registers.set(Reg8::A, result);
        4
    }
    pub(super) fn and_a_hl(&mut self, bus: &Bus) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = bus.read(self.registers.get16(Reg16::HL));
        let result = self.and(lhs, rhs);
        self.registers.set(Reg8::A, result);
        8
    }
    pub(super) fn and_a_n8(&mut self, bus: &Bus) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.fetch(bus);
        let result = self.and(lhs, rhs);
        self.registers.set(Reg8::A, result);
        8
    }
    fn xor(&mut self, lhs: u8, rhs: u8) -> u8 {
        let result = lhs ^ rhs;
        self.registers.set_flag(Flag::Z, result == 0);
        self.registers.set_flag(Flag::N, false);
        self.registers.set_flag(Flag::H, false);
        self.registers.set_flag(Flag::C, false);
        result
    }
    pub(super) fn xor_a_r8(&mut self, reg: Reg8) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.registers.get(reg);
        let result = self.xor(lhs, rhs);
        self.registers.set(Reg8::A, result);
        4
    }
    pub(super) fn xor_a_hl(&mut self, bus: &Bus) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = bus.read(self.registers.get16(Reg16::HL));
        let result = self.xor(lhs, rhs);
        self.registers.set(Reg8::A, result);
        8
    }
    pub(super) fn xor_a_n8(&mut self, bus: &Bus) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.fetch(bus);
        let result = self.xor(lhs, rhs);
        self.registers.set(Reg8::A, result);
        8
    }
    fn or(&mut self, lhs: u8, rhs: u8) -> u8 {
        let result = lhs | rhs;
        self.registers.set_flag(Flag::Z, result == 0);
        self.registers.set_flag(Flag::N, false);
        self.registers.set_flag(Flag::H, false);
        self.registers.set_flag(Flag::C, false);
        result
    }
    pub(super) fn or_a_r8(&mut self, reg: Reg8) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.registers.get(reg);
        let result = self.or(lhs, rhs);
        self.registers.set(Reg8::A, result);
        4
    }
    pub(super) fn or_a_hl(&mut self, bus: &Bus) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = bus.read(self.registers.get16(Reg16::HL));
        let result = self.or(lhs, rhs);
        self.registers.set(Reg8::A, result);
        8
    }
    pub(super) fn or_a_n8(&mut self, bus: &Bus) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.fetch(bus);
        let result = self.or(lhs, rhs);
        self.registers.set(Reg8::A, result);
        8
    }
    fn cp(&mut self, lhs: u8, rhs: u8) {
        self.sub(lhs, rhs);
    }
    pub(super) fn cp_a_r8(&mut self, reg: Reg8) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.registers.get(reg);
        self.cp(lhs, rhs);
        4
    }
    pub(super) fn cp_a_n8(&mut self, bus: &Bus) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = self.fetch(bus);
        self.cp(lhs, rhs);
        8
    }
    pub(super) fn cp_a_hl(&mut self, bus: &Bus) -> u8 {
        let lhs = self.registers.get(Reg8::A);
        let rhs = bus.read(self.registers.get16(Reg16::HL));
        self.cp(lhs, rhs);
        8
    }
    pub(super) fn add_hl_r16(&mut self, reg: Reg16) -> u8 {
        let lhs = self.registers.get16(Reg16::HL);
        let rhs = self.registers.get16(reg);
        let low_lhs = lhs & 0x0FFF;
        let low_rhs = rhs & 0x0FFF;
        let sum = low_lhs + low_rhs;
        let hc = sum > 0x0FFF;

        let (total, carry) = lhs.overflowing_add(rhs);
        // Keeps previous instruction Z flag
        self.registers.set_flag(Flag::N, false);
        self.registers.set_flag(Flag::H, hc);
        self.registers.set_flag(Flag::C, carry);
        self.registers.set16(Reg16::HL, total);
        8
    }
    fn add_signed(&mut self, sp: u16, value: u8) -> u16 {
        let hc = (sp & 0x0F) + (value as u16 & 0x0F) > 0x0F;
        let carry = (sp & 0xFF) + value as u16 > 0xFF;
        let result = sp.wrapping_add_signed(value as i8 as i16);
        self.registers.set_flag(Flag::Z, false);
        self.registers.set_flag(Flag::N, false);
        self.registers.set_flag(Flag::H, hc);
        self.registers.set_flag(Flag::C, carry);
        result
    }
    pub(super) fn add_sp_e8(&mut self, bus: &Bus) -> u8 {
        let sp = self.registers.get16(Reg16::SP);
        let value = self.fetch(bus);
        let result = self.add_signed(sp, value);
        self.registers.set16(Reg16::SP, result);
        16
    }
    pub(super) fn ld_hl_sp_e8(&mut self, bus: &Bus) -> u8 {
        let sp = self.registers.get16(Reg16::SP);
        let value = self.fetch(bus);
        let result = self.add_signed(sp, value);
        self.registers.set16(Reg16::HL, result);
        12
    }
    // Decimal adjust accumulator
    pub(super) fn daa(&mut self) -> u8 {
        let a = self.registers.get(Reg8::A);
        let n = self.registers.get_flag(Flag::N);
        let hc = self.registers.get_flag(Flag::H);
        let carry = self.registers.get_flag(Flag::C);

        let mut correction = 0u8;

        if carry || (!n && a > 0x99) {
            correction += 0x60;
            self.registers.set_flag(Flag::C, true);
        }

        if hc || (!n && (a & 0x0F) > 0x09) {
            correction += 0x06;
        }

        let result = if n {
            a.wrapping_sub(correction)
        } else {
            a.wrapping_add(correction)
        };
        self.registers.set_flag(Flag::H, false);
        self.registers.set(Reg8::A, result);
        self.registers.set_flag(Flag::Z, result == 0);
        4
    }
    // Complement Accumulator
    pub(super) fn cpl(&mut self) -> u8 {
        let a = self.registers.get(Reg8::A);
        self.registers.set(Reg8::A, !a);
        self.registers.set_flag(Flag::N, true);
        self.registers.set_flag(Flag::H, true);
        4
    }
    // Set Carry flag
    pub(super) fn scf(&mut self) -> u8 {
        self.registers.set_flag(Flag::N, false);
        self.registers.set_flag(Flag::H, false);
        self.registers.set_flag(Flag::C, true);
        4
    }
    // Complement Carry flag
    pub(super) fn ccf(&mut self) -> u8 {
        let carry = self.registers.get_flag(Flag::C);
        self.registers.set_flag(Flag::N, false);
        self.registers.set_flag(Flag::H, false);
        self.registers.set_flag(Flag::C, !carry);
        4
    }
    // Rotate left circular accumulator
    pub(super) fn rlca(&mut self) -> u8 {
        let mut a = self.registers.get(Reg8::A);
        let carry = (a & 0b1000_0000) != 0;
        a = a.rotate_left(1);
        self.registers.set_flag(Flag::Z, false);
        self.registers.set_flag(Flag::N, false);
        self.registers.set_flag(Flag::H, false);
        self.registers.set_flag(Flag::C, carry);
        self.registers.set(Reg8::A, a);
        4
    }
    // Rotate right circular accumulator
    pub(super) fn rrca(&mut self) -> u8 {
        let mut a = self.registers.get(Reg8::A);
        let carry = (a & 0b0000_0001) != 0;
        a = a.rotate_right(1);
        self.registers.set_flag(Flag::Z, false);
        self.registers.set_flag(Flag::N, false);
        self.registers.set_flag(Flag::H, false);
        self.registers.set_flag(Flag::C, carry);
        self.registers.set(Reg8::A, a);
        4
    }
    pub(super) fn rla(&mut self) -> u8 {
        let mut a = self.registers.get(Reg8::A);
        let carry_in = self.registers.get_flag(Flag::C) as u8;
        let carry_out = (a & 0b1000_0000) != 0;
        a = a << 1;
        a |= carry_in;
        self.registers.set_flag(Flag::Z, false);
        self.registers.set_flag(Flag::H, false);
        self.registers.set_flag(Flag::N, false);
        self.registers.set_flag(Flag::C, carry_out);
        self.registers.set(Reg8::A, a);
        4
    }
    pub(super) fn rra(&mut self) -> u8 {
        let mut a = self.registers.get(Reg8::A);
        let carry_in = self.registers.get_flag(Flag::C) as u8;
        let carry_out = (a & 0b0000_0001) != 0;
        a >> 1;
        a |= carry_in << 7;
        self.registers.set_flag(Flag::Z, false);
        self.registers.set_flag(Flag::H, false);
        self.registers.set_flag(Flag::N, false);
        self.registers.set_flag(Flag::C, carry_out);
        self.registers.set(Reg8::A, a);
        4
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
}
