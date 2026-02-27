//! # derive-mmio-example
//!
//! A very basic peripheral example using derive-mmio and bitbybit

#![no_std]
#![deny(missing_docs)]

use arbitrary_int::u23;
use bitbybit::{bitenum, bitfield};

/// Represents a UART
pub struct Uart<'a> {
    regs: MmioUartRegisters<'a>,
}

impl<'a> Uart<'a> {
    /// Create a UART driver, with the UART at the given address
    pub const fn new(regs: MmioUartRegisters<'a>) -> Uart<'a> {
        Uart { regs }
    }

    /// Configure the UART
    pub fn configure(&mut self, enabled: bool, baud: u32, parity: Parity) {
        self.regs.modify_control(|w| {
            w.with_baud_rate(u23::from_u32(baud));
            w.with_enable(enabled);
            w.with_parity(parity);
            w
        });
    }

    /// Transmit a byte
    ///
    /// Blocks until space available
    pub fn transmit(&mut self, byte: u8) {
        while !self.regs.read_status().tx_ready() {
            core::hint::spin_loop();
        }
        self.regs.write_fifo(byte as u32);
    }
}

/// Describes the UART's registers
///
/// Use the [`MmioUartRegisters`] type to access a particular UART at a particular address.
#[derive(derive_mmio::Mmio)]
#[repr(C)]
pub struct UartRegisters {
    /// Data FIFO
    ///
    /// * Read here to get a byte from the FIFO
    /// * Write here to put a byte into the FIFO
    #[mmio(Read, Write)]
    pub fifo: u32,
    /// Control Register
    ///
    /// Adjust various UART settings
    #[mmio(Read, Write, Modify)]
    pub control: Control,
    /// Status Register
    ///
    /// Read-only UART status
    #[mmio(PureRead)]
    pub status: Status,
}

/// Control Register
#[bitfield(u32, debug, exclusive)]
pub struct Control {
    /// Parity bits for a byte
    #[bits(24..=25, rw)]
    parity: Option<Parity>,
    /// Baud Rate
    #[bits(1..=23, rw)]
    baud_rate: u23,
    /// Is this peripheral enabled
    #[bit(0, rw)]
    enable: bool,
}

/// Parity bits for a byte
#[derive(Debug)]
#[bitenum(u2, exhaustive = false)]
pub enum Parity {
    /// No parity
    None = 0,
    /// Odd parity
    Odd = 1,
    /// Even parity
    Even = 2,
}

/// Status Register
#[bitfield(u32, debug, exclusive)]
pub struct Status {
    /// Does the RX FIFO have data?
    #[bit(1, rw)]
    rx_ready: bool,
    /// Does the TX FIFO have data?
    #[bit(0, rw)]
    tx_ready: bool,
}
