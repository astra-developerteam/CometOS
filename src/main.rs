#![no_std]
#![no_main]
#![feature(abi_x86_interrupt)]

#[macro_use]
mod vga_buffer;
mod gdt;
mod interrupts;
mod timer;
mod keyboard;

use core::panic::PanicInfo;

#[no_mangle]
pub extern "C" fn _start() -> ! {
    println!("CometOS v0.2.0");
    println!("A Rust OS inspired by Redox OS");
    println!("[OK] Kernel loaded");

    gdt::init();
    println!("[OK] GDT initialized");

    interrupts::init_idt();
    println!("[OK] IDT initialized");
    interrupts::init_pic();
    println!("[OK] PIC initialized");

    timer::init_pit();
    println!("[OK] PIT timer initialized (100Hz)");

    x86_64::instructions::interrupts::enable();
    println!("[OK] Interrupts enabled");
    println!();
    println!("Type. 'exit' to halt. Backspace to delete.");
    print!("> ");

    let mut input = [0u8; 256];
    let mut pos = 0;

    loop {
        x86_64::instructions::interrupts::enable();
        x86_64::instructions::hlt();
        x86_64::instructions::interrupts::disable();

        while let Some(c) = keyboard::read_key() {
            match c {
                '\n' => {
                    println!();
                    if input[..pos] == [b'e', b'x', b'i', b't'] {
                        println!("Halting.");
                        loop { x86_64::instructions::hlt(); }
                    }
                    if pos > 0 {
                        let s = core::str::from_utf8(&input[..pos]).unwrap_or("?");
                        println!("echo: {}", s);
                    }
                    pos = 0;
                    print!("> ");
                }
                '\x7f' => {
                    if pos > 0 {
                        pos -= 1;
                        print!("\x08");
                    }
                }
                c if (pos < 255) => {
                    input[pos] = c as u8;
                    pos += 1;
                    print!("{}", c);
                }
                _ => {}
            }
        }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    print!("PANIC: {}", info);
    loop {
        x86_64::instructions::hlt();
    }
}
