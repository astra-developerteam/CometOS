use x86_64::instructions::port::Port;
use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame};

lazy_static::lazy_static! {
    static ref IDT: InterruptDescriptorTable = {
        let mut idt = InterruptDescriptorTable::new();
        idt[0].set_handler_fn(divide_error_handler);
        idt[3].set_handler_fn(breakpoint_handler);
        idt[4].set_handler_fn(overflow_handler);
        idt[6].set_handler_fn(invalid_opcode_handler);
        unsafe {
            idt[8].set_handler_fn(double_fault_handler)
                .set_stack_index(crate::gdt::DOUBLE_FAULT_IST_INDEX);
        }
        idt[12].set_handler_fn(stack_segment_fault_handler);
        idt[13].set_handler_fn(general_protection_fault_handler);
        idt[14].set_handler_fn(page_fault_handler);
        idt[0x20].set_handler_fn(timer_handler);
        idt[0x21].set_handler_fn(keyboard_handler);
        idt
    };
}

pub fn init_idt() {
    IDT.load();
}

unsafe fn send_eoi() {
    Port::new(0x20).write(0x20u8);
}

pub fn init_pic() {
    let mut cmd = Port::<u8>::new(0x20);
    let mut data = Port::<u8>::new(0x21);

    unsafe {
        cmd.write(0x11);
        data.write(0x20);
        data.write(0x04);
        data.write(0x01);
        data.write(0x00);
    }

    let mut cmd_slave = Port::<u8>::new(0xa0);
    let mut data_slave = Port::<u8>::new(0xa1);

    unsafe {
        cmd_slave.write(0x11);
        data_slave.write(0x28);
        data_slave.write(0x02);
        data_slave.write(0x01);
        data_slave.write(0x00);
    }
}

extern "x86-interrupt" fn breakpoint_handler(stack_frame: InterruptStackFrame) {
    println!("EXCEPTION: BREAKPOINT\n{:#?}", stack_frame);
}

extern "x86-interrupt" fn double_fault_handler(stack_frame: InterruptStackFrame) {
    println!("EXCEPTION: DOUBLE FAULT\n{:#?}", stack_frame);
    loop {
        x86_64::instructions::hlt();
    }
}

extern "x86-interrupt" fn page_fault_handler(stack_frame: InterruptStackFrame) {
    println!("EXCEPTION: PAGE FAULT\n{:#?}", stack_frame);
    loop {
        x86_64::instructions::hlt();
    }
}

extern "x86-interrupt" fn general_protection_fault_handler(stack_frame: InterruptStackFrame) {
    println!("EXCEPTION: GENERAL PROTECTION FAULT\n{:#?}", stack_frame);
    loop {
        x86_64::instructions::hlt();
    }
}

extern "x86-interrupt" fn invalid_opcode_handler(stack_frame: InterruptStackFrame) {
    println!("EXCEPTION: INVALID OPCODE\n{:#?}", stack_frame);
    loop {
        x86_64::instructions::hlt();
    }
}

extern "x86-interrupt" fn stack_segment_fault_handler(stack_frame: InterruptStackFrame) {
    println!("EXCEPTION: STACK SEGMENT FAULT\n{:#?}", stack_frame);
    loop {
        x86_64::instructions::hlt();
    }
}

extern "x86-interrupt" fn overflow_handler(stack_frame: InterruptStackFrame) {
    println!("EXCEPTION: OVERFLOW\n{:#?}", stack_frame);
}

extern "x86-interrupt" fn divide_error_handler(stack_frame: InterruptStackFrame) {
    println!("EXCEPTION: DIVIDE ERROR\n{:#?}", stack_frame);
    loop {
        x86_64::instructions::hlt();
    }
}

extern "x86-interrupt" fn timer_handler(_stack_frame: InterruptStackFrame) {
    crate::timer::tick();
    unsafe { send_eoi(); }
}

extern "x86-interrupt" fn keyboard_handler(_stack_frame: InterruptStackFrame) {
    let scancode = unsafe { Port::<u8>::new(0x60).read() };
    crate::keyboard::handle_scancode(scancode);
    unsafe { send_eoi(); }
}
