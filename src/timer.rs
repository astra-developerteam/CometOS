use spin::Mutex;

pub static TICKS: Mutex<u64> = Mutex::new(0);

pub fn init_pit() {
    let divisor: u16 = 11932;
    unsafe {
        x86_64::instructions::port::Port::new(0x43).write(0x36u8);
        x86_64::instructions::port::Port::new(0x40).write((divisor & 0xFF) as u8);
        x86_64::instructions::port::Port::new(0x40).write((divisor >> 8) as u8);
    }
}

pub fn tick() {
    *TICKS.lock() += 1;
}
