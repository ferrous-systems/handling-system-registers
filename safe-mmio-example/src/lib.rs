//! # safe-mmio-example
//!
//! A very basic peripheral example using safe-mmio

#![no_std]
#![deny(missing_docs)]

use bitflags::bitflags;
use safe_mmio::{
    UniqueMmioPointer, field,
    fields::{ReadPure, ReadWrite},
};
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

/// UART parity
pub enum Parity {
    /// No Parity
    None,
    /// Odd Parity
    Odd,
    /// Even Parity
    Even,
}

/// Represents a UART
pub struct Uart<'a> {
    regs: UniqueMmioPointer<'a, UartRegisters>,
}

impl<'a> Uart<'a> {
    /// Create a UART driver, with the UART at the given address
    pub const fn new(regs: UniqueMmioPointer<'a, UartRegisters>) -> Uart<'a> {
        Uart { regs }
    }

    /// Configure the UART
    pub fn configure(&mut self, enabled: bool, baud: u32, parity: Parity) {
        let p = match parity {
            Parity::None => Control::empty(),
            Parity::Odd => Control::PARITY_ENABLE,
            Parity::Even => Control::PARITY_ENABLE | Control::PARITY_EVEN,
        };
        let en = if enabled {
            Control::ENABLE
        } else {
            Control::empty()
        };
        let baud = Control::from_bits((baud << 1) & Control::BAUD_RATE.bits()).unwrap();
        field!(self.regs, control).write(p | en | baud);
    }

    /// Transmit a byte
    ///
    /// Blocks until space available
    pub fn transmit(&mut self, byte: u8) {
        while !field!(self.regs, status).read().contains(Status::TX_READY) {
            core::hint::spin_loop();
        }
        field!(self.regs, fifo).write(byte as u32);
    }
}

/// Describes the UART's registers
#[derive(Clone, Eq, FromBytes, Immutable, IntoBytes, KnownLayout, PartialEq)]
#[repr(C, align(4))]
pub struct UartRegisters {
    /// Data FIFO
    ///
    /// * Read here to get a byte from the FIFO
    /// * Write here to put a byte into the FIFO
    pub fifo: ReadWrite<u32>,
    /// Control Register
    ///
    /// Adjust various UART settings
    pub control: ReadWrite<Control>,
    /// Status Register
    ///
    /// Read-only UART status
    pub status: ReadPure<Status>,
}

/// Control Register
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Eq, FromBytes, Immutable, IntoBytes, KnownLayout, PartialEq)]
pub struct Control(u32);

/// Status Register
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Eq, FromBytes, Immutable, IntoBytes, KnownLayout, PartialEq)]
pub struct Status(u32);

bitflags! {
    impl Control: u32 {
        /// Is this peripheral enabled
        const ENABLE = 1 << 0;
        /// Baud Rate
        const BAUD_RATE = 0x7F_FFFF << 1;
        /// Parity Enabled
        const PARITY_ENABLE = 0b01 << 24;
        /// Even Parity
        const PARITY_EVEN = 0b10 << 24;
    }

    impl Status: u32 {
        /// Does the RX FIFO have data?
        const RX_READY = 0b10;
        /// Does the TX FIFO have data?
        const TX_READY = 0b01;
    }
}
