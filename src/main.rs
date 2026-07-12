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
    println!("Type anything. Press Ctrl-C to reboot.");
    println!("> ");

    let mut input = [0u8; 256];
    let mut pos = 0;

    loop {
        x86_64::instructions::interrupts::enable();
        x86_64::instructions::hlt();
        x86_64::instructions::interrupts::disable();

        if let Some(c) = keyboard::read_key() {
            match c {
                '\n' => {
                    println!();
                    if pos > 0 {
                        if input[..pos] == [b'e', b'x', b'i', b't'] {
                            println!("Goodbye!");
                            break;
                        }
                        println!("You typed: {}", core::str::from_utf8(&input[..pos]).unwrap_or("?"));
                    }
                    pos = 0;
                    print!("> ");
                }
                '\x7f' => {
                    if pos > 0 {
                        pos -= 1;
                        print!("\x7f");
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

        let ticks = *timer::TICKS.lock();
        if ticks % 100 == 0 && ticks > 0 {
            print!("\rTicks: {}  ", ticks);
        }
    }

    loop {
        x86_64::instructions::hlt();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    print!("PANIC: {}", info);
    loop {
        x86_64::instructions::hlt();
    }
}
