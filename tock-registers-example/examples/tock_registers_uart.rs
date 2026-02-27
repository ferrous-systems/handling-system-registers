//! Example of using tock-register API

#![no_std]
#![no_main]

use tock_registers_example::{MyUartRegisters, Uart};

/// Example program
pub fn main() {
    let mut uart = unsafe { Uart::new(0x4000_0000 as *mut MyUartRegisters) };
    uart.transmit(b'X');
}

#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
