//! Example of using safe-mmio API

#![no_std]
#![no_main]

use core::ptr::NonNull;
use safe_mmio::UniqueMmioPointer;
use safe_mmio_example::{UartRegisters, Uart};

/// Example program
pub fn main() {
    let ptr = unsafe {
        UniqueMmioPointer::new(NonNull::new_unchecked(0x4000_0000 as *mut UartRegisters))
    };
    let mut uart = Uart::new(ptr);
    uart.configure(true, 115_200, parity::Value::None);
    uart.transmit(b'X');
}

#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
