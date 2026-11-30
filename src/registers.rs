#[derive(Debug)]
pub struct Registers {
    a: u8,
    f: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    h: u8,
    l: u8,
    pc: u16,
    sp: u16,
}

#[derive(Clone, Copy)]
pub enum Reg8 {
    A,
    B,
    C,
    D,
    E,
    H,
    L,
}

#[derive(Clone, Copy)]
pub enum Reg16 {
    AF,
    BC,
    DE,
    HL,
    SP,
    PC
}

#[derive(Clone, Copy)]
pub enum Flag {
    Z = 0b1000_0000,
    N = 0b0100_0000,
    H = 0b0010_0000,
    C = 0b0001_0000,
}

impl Reg8 {
    pub fn from_id(id: u8) -> Self {
        match id {
            0 => Self::B,
            1 => Self::C,
            2 => Self::D,
            3 => Self::E,
            4 => Self::H,
            5 => Self::L,
            7 => Self::A,
            _ => panic!("invalid register id: {}", id),
        }
    }
}

impl Registers {
    pub fn new() -> Self {
        Self {
            a: 0,
            f: 0,
            b: 0,
            c: 0,
            d: 0,
            e: 0,
            h: 0,
            l: 0,
            pc: 0,
            sp: 0,
        }
    }
    pub fn get_bc(&self) -> u16 {
        let mut value = self.b as u16;
        value <<= 8;
        value |= self.c as u16;
        value
    }
    pub fn set_bc(&mut self, num: u16) {
        let c = num as u8;
        let b = (num >> 8) as u8;
        self.b = b;
        self.c = c;
    }
    pub fn get_flag(&self, flag: Flag) -> bool {
        let mask = flag as u8;
        self.f & mask != 0
    }
    pub fn set_flag(&mut self, flag: Flag, enabled: bool) {
        let mask = flag as u8;
        if enabled {
            self.f |= mask; 
        } else {
            self.f &= !mask;
        }
    }
    pub fn get16(&self, reg: Reg16) -> u16 {
        match reg {
            Reg16::BC => ((self.b as u16) << 8) | self.c as u16,
            Reg16::DE => ((self.d as u16) << 8) | self.e as u16,
            Reg16::HL => ((self.h as u16) << 8) | self.l as u16,
            Reg16::AF => ((self.a as u16) << 8) | self.f as u16,
            Reg16::SP => self.sp,
            Reg16::PC => self.pc,
        }
    }
    pub fn set16(&mut self, reg: Reg16, value: u16) {
        match reg {
            Reg16::BC => { self.b = (value >> 8) as u8; self.c = value as u8 },
            Reg16::DE => { self.d = (value >> 8) as u8; self.e = value as u8 },
            Reg16::HL => { self.h = (value >> 8) as u8; self.l = value as u8 },
            Reg16::AF => { self.a = (value >> 8) as u8; self.f = (value as u8) & 0b1111_0000 },
            Reg16::SP => self.sp = value,
            Reg16::PC => self.pc = value,
        }
    }
    pub fn get(&self, reg: Reg8) -> u8 {
        match reg {
            Reg8::A => self.a,
            Reg8::B => self.b,
            Reg8::C => self.c,
            Reg8::D => self.d,
            Reg8::E => self.e,
            Reg8::H => self.h,
            Reg8::L => self.l,
        }
    }
    pub fn set(&mut self, reg: Reg8, value: u8) {
        match reg {
            Reg8::A => self.a = value,
            Reg8::B => self.b = value,
            Reg8::C => self.c = value,
            Reg8::D => self.d = value,
            Reg8::E => self.e = value,
            Reg8::H => self.h = value,
            Reg8::L => self.l = value,
        }
    }
    pub fn get_pc(&self) -> u16 {
        self.pc
    }
    pub fn increment_pc(&mut self) {
        self.pc = self.pc.wrapping_add(1);
    }
}
