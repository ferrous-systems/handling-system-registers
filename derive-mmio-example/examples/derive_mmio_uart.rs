//! Example of using derive-mmio API

#![no_std]
#![no_main]

use derive_mmio_example::{MyUartRegisters, Uart};

/// Example program
pub fn main() {
    let regs = unsafe { MyUartRegisters::new_mmio_at(0x4000_0000) };
    let mut uart = Uart::new(regs);
    uart.transmit(b'X');
}

#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
