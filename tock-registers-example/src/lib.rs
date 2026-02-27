//! # tock-registers-example
//!
//! A very basic peripheral example using tock-registers

#![no_std]

// I can't seem add enough documentation to the bitflags! code to satisfy this
// #![deny(missing_docs)]

use tock_registers::registers::{ReadOnly, ReadWrite};
use tock_registers::{register_bitfields, register_structs};

/// Represents a UART
pub struct Uart {
    regs: &'static mut UartRegisters,
}

impl Uart {
    /// Create a UART driver, with the UART at the given address
    ///
    /// # Safety
    ///
    /// The pointer `addr` must point to a valid UART structure, with
    /// appropriate alignment.
    pub const unsafe fn new(addr: *mut UartRegisters) -> Uart {
        Uart {
            regs: unsafe { &mut *addr },
        }
    }

    /// Configure the UART
    pub fn configure(&mut self, enabled: bool, baud: u32, parity: Control::parity::Value) {
        use tock_registers::interfaces::ReadWriteable;

        self.regs.control.modify(
            Control::parity.val(parity as u32)
                + Control::enable.val(enabled as u32)
                + Control::baud_rate.val(baud),
        );
    }

    /// Transmit a byte
    ///
    /// Blocks until space available
    pub fn transmit(&mut self, byte: u8) {
        use tock_registers::interfaces::{Readable, Writeable};

        while self.regs.status.read(Status::tx_ready) == 0 {
            core::hint::spin_loop();
        }
        self.regs.fifo.set(byte as u32);
    }
}

register_structs! {
    /// Describes the UART's registers
    pub UartRegisters {
        /// Data FIFO
        ///
        /// * Read here to get a byte from the FIFO
        /// * Write here to put a byte into the FIFO
        (0x000 => pub fifo: ReadWrite<u32>),
        /// Control Register
        ///
        /// Adjust various UART settings
        (0x004 => pub control: ReadWrite<u32, Control::Register>),
        /// Status Register
        ///
        /// Read-only UART status
        (0x008 => pub status: ReadOnly<u32, Status::Register>),
        // End of peripheral
        (0x00C => @END),
    }
}

register_bitfields![u32,
     /// Control Register
    pub Control [
        /// Parity bits for a byte
        parity OFFSET(24) NUMBITS(2) [
            /// No Parity
            None = 0,
            /// Odd Parity
            Odd = 1,
            /// Even Parity
            Even = 3
        ],
        /// Baud Rate
        baud_rate OFFSET(1) NUMBITS(23) [],
        /// Is this peripheral enabled
        enable OFFSET(0) NUMBITS(1) [],
    ],
    /// Status Register
    pub Status [
        rx_ready OFFSET(1) NUMBITS(1) [
            Yes = 1,
            No = 0
        ],
        tx_ready OFFSET(0) NUMBITS(1) [
            Yes = 1,
            No = 0
        ]
    ]
];
