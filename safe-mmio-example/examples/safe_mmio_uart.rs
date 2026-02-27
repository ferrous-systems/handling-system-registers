//! Example of using safe-mmio API

#![no_std]
#![no_main]

use core::ptr::NonNull;
use safe_mmio::UniqueMmioPointer;
use safe_mmio_example::{MyUartRegisters, Uart};

/// Example program
pub fn main() {
    let ptr = unsafe {
        UniqueMmioPointer::new(NonNull::new_unchecked(0x4000_0000 as *mut MyUartRegisters))
    };
    let mut uart = Uart::new(ptr);
    uart.transmit(b'X');
}

#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
