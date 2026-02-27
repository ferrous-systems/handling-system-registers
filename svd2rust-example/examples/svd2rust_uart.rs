//! Example of using svd2rust API

#![no_std]
#![no_main]

/// Represents a UART
pub struct Uart {
    regs: svd2rust_example::Myuart,
}

impl Uart {
    /// Create a UART driver, from the given low-level object
    pub const fn new(regs: svd2rust_example::Myuart) -> Uart {
        Uart { regs }
    }

    /// Transmit a byte
    ///
    /// Blocks until space available
    pub fn transmit(&mut self, byte: u8) {
        while self.regs.status().read().tx_ready().is_no() {
            core::hint::spin_loop();
        }
        self.regs.data().write(|w| unsafe { w.byte().bits(byte) });
    }
}

/// Example program
pub fn main() {
    let p = unsafe { svd2rust_example::Peripherals::steal() };
    let mut uart = Uart::new(p.myuart);
    uart.transmit(b'X');
}

#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
