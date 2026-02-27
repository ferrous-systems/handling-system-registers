//! Example of using svd2rust API

#![no_std]
#![no_main]

/// Represents a UART
pub struct Uart {
    regs: svd2rust_example::Uart,
}

impl Uart {
    /// Create a UART driver, from the given low-level object
    pub const fn new(regs: svd2rust_example::Uart) -> Uart {
        Uart { regs }
    }

    /// Enable the UART
    pub fn enable(&mut self) {
        self.regs.control().modify(|_r, w| {
            w.en().set_bit();
            w
        });
    }

    /// Configure the UART
    pub fn configure(
        &mut self,
        enabled: bool,
        baud: u32,
        parity: svd2rust_example::Uart::control::Parity,
    ) {
        self.regs.control().modify(|_r, w| {
            w.en().bit(enabled);
            unsafe {
                w.baud_rate().bits(baud);
            }
            w.parity().variant(parity);
            w
        });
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
    let mut uart = Uart::new(p.Uart);
    uart.configure(true, 115_200, svd2rust_example::Uart::control::Parity::None);
    uart.transmit(b'X');
}

#[panic_handler]
fn panic_handler(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
