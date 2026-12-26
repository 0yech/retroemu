mod alu;
mod load;
#[cfg(test)]
mod tests;

use crate::bus::Bus;
use crate::registers::{Flag, Reg8, Reg16, Registers};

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
    pub fn step(&mut self, bus: &mut Bus) -> u8 {
        let opcode = self.fetch(bus);

        match opcode {
            0x00 => 4,
            0x01 => self.ld_r16_n16(bus, Reg16::BC), // LD BC, n16
            0x02 => self.ld_r16mem_a(bus, Reg16::BC),
            0x03 => self.inc_r16(Reg16::BC),
            0x04 => self.inc_r8(Reg8::B),
            0x05 => self.dec_r8(Reg8::B),
            0x06 => self.ld_r8_n8(bus, Reg8::B),
            0x07 => self.rlca(),
            0x0A => self.ld_a_r16mem(bus, Reg16::BC),
            0x0B => self.dec_r16(Reg16::BC),
            0x0C => self.inc_r8(Reg8::C),
            0x0D => self.dec_r8(Reg8::C),
            0x0E => self.ld_r8_n8(bus, Reg8::C),
            0x0F => self.rrca(),
            0x09 => self.add_hl_r16(Reg16::BC),
            0x12 => self.ld_r16mem_a(bus, Reg16::DE),
            0x11 => self.ld_r16_n16(bus, Reg16::DE), // LD DE, n16
            0x13 => self.inc_r16(Reg16::DE),
            0x14 => self.inc_r8(Reg8::D),
            0x15 => self.dec_r8(Reg8::D),
            0x16 => self.ld_r8_n8(bus, Reg8::D),
            0x17 => self.rla(),
            0x19 => self.add_hl_r16(Reg16::DE),
            0x1A => self.ld_a_r16mem(bus, Reg16::DE),
            0x1B => self.dec_r16(Reg16::DE),
            0x1C => self.inc_r8(Reg8::E),
            0x1D => self.dec_r8(Reg8::E),
            0x1E => self.ld_r8_n8(bus, Reg8::E),
            0x1F => self.rra(),
            0x21 => self.ld_r16_n16(bus, Reg16::HL), // LD HL, n16
            0x22 => self.ld_hli_a(bus),
            0x23 => self.inc_r16(Reg16::HL),
            0x24 => self.inc_r8(Reg8::H),
            0x25 => self.dec_r8(Reg8::H),
            0x26 => self.ld_r8_n8(bus, Reg8::H),
            0x27 => self.daa(),
            0x29 => self.add_hl_r16(Reg16::HL),
            0x2A => self.ld_a_hli(bus),
            0x2B => self.dec_r16(Reg16::HL),
            0x2C => self.inc_r8(Reg8::L),
            0x2D => self.dec_r8(Reg8::L),
            0x2E => self.ld_r8_n8(bus, Reg8::L),
            0x2F => self.cpl(),
            0x31 => self.ld_r16_n16(bus, Reg16::SP), // LD SP, n16
            0x32 => self.ld_hld_a(bus),
            0x33 => self.inc_r16(Reg16::SP),
            0x34 => self.inc_hl(bus),
            0x35 => self.dec_hl(bus),
            0x36 => self.ld_hl_n8(bus),
            0x37 => self.scf(),
            0x39 => self.add_hl_r16(Reg16::SP),
            0x3A => self.ld_a_hld(bus),
            0x3B => self.dec_r16(Reg16::SP),
            0x3C => self.inc_r8(Reg8::A),
            0x3D => self.dec_r8(Reg8::A),
            0x3E => self.ld_r8_n8(bus, Reg8::A),
            0x3F => self.ccf(),
            // LD r8/hl r8/hl
            0x40..=0x7F => {
                let src = opcode & 0b0000_0111;
                let dst = (opcode >> 3) & 0b0000_0111;
                if src == 6 && dst == 6 {
                    panic!("not impl");
                } else if src == 6 {
                    self.ld_r8_hl(bus, Reg8::from_id(dst))
                } else if dst == 6 {
                    self.ld_hl_r8(bus, Reg8::from_id(src))
                } else {
                    let src = Reg8::from_id(src);
                    let dst = Reg8::from_id(dst);
                    self.ld_r8_r8(dst, src)
                }
            }
            // ADD A
            0x80..=0x87 => {
                let id = opcode & 0b0000_0111;
                if id == 6 {
                    self.add_a_hl(bus)
                } else {
                    let id = Reg8::from_id(id);
                    self.add_a_r8(id)
                }
            }
            // ADD CARRY
            0x88..=0x8F => {
                let id = opcode & 0b0000_0111;
                if id == 6 {
                    self.adc_a_hl(bus)
                } else {
                    let id = Reg8::from_id(id);
                    self.adc_a_r8(id)
                }
            }
            // SUB
            0x90..=0x97 => {
                let id = opcode & 0b0000_0111;
                if id == 6 {
                    self.sub_a_hl(bus)
                } else {
                    let id = Reg8::from_id(id);
                    self.sub_a_r8(id)
                }
            }
            // SUB CARRY
            0x98..=0x9F => {
                let id = opcode & 0b0000_0111;
                if id == 6 {
                    self.sbc_a_hl(bus)
                } else {
                    let id = Reg8::from_id(id);
                    self.sbc_a_r8(id)
                }
            }
            // AND
            0xA0..=0xA7 => {
                let id = opcode & 0b0000_0111;
                if id == 6 {
                    self.and_a_hl(bus)
                } else {
                    let id = Reg8::from_id(id);
                    self.and_a_r8(id)
                }
            }
            // XOR
            0xA8..=0xAF => {
                let id = opcode & 0b0000_0111;
                if id == 6 {
                    self.xor_a_hl(bus)
                } else {
                    let id = Reg8::from_id(id);
                    self.xor_a_r8(id)
                }
            }
            // OR
            0xB0..=0xB7 => {
                let id = opcode & 0b0000_0111;
                if id == 6 {
                    self.or_a_hl(bus)
                } else {
                    let id = Reg8::from_id(id);
                    self.or_a_r8(id)
                }
            }
            // CP
            0xB8..=0xBF => {
                let id = opcode & 0b0000_0111;
                if id == 6 {
                    self.cp_a_hl(bus)
                } else {
                    let id = Reg8::from_id(id);
                    self.cp_a_r8(id)
                }
            }
            0xC6 => self.add_a_n8(bus),
            0xCE => self.adc_a_n8(bus),
            0xD6 => self.sub_a_n8(bus),
            0xDE => self.sbc_a_n8(bus),
            0xE6 => self.and_a_n8(bus),
            0xE8 => self.add_sp_e8(bus),
            0xEE => self.xor_a_n8(bus),
            0xF6 => self.or_a_n8(bus),
            0xF8 => self.ld_hl_sp_e8(bus),
            0xFE => self.cp_a_n8(bus),
            _ => panic!("not impl"),
        }
    }
}
