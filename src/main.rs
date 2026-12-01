mod bus;
mod cpu;
mod registers;

use bus::Bus;
use cpu::Cpu;

fn main() {
    let mut cpu = Cpu::new();
    let mut bus = Bus::new();

    bus.write(0x0000, 0x3E); // LD A, n8
    bus.write(0x0001, 0x0F); // val
    bus.write(0x0002, 0x3C); // INC A
    cpu.step(&mut bus);
    cpu.step(&mut bus);
    dbg!(cpu.get_registers());
}
