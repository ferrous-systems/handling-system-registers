//! # tock-registers-example
//!
//! A very basic peripheral example using tock-registers

use tock_registers::registers::{ReadOnly, ReadWrite};
use tock_registers::{register_bitfields, register_structs};

register_structs! {
    /// A driver for a fake UART
    pub MyUart {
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
        /// Number of stop bits in a frame
        stop_bits OFFSET(24) NUMBITS(2) [
            /// No stop bits
            None = 0,
            /// One stop bit
            One = 1,
            /// Two stop bits
            Two = 2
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
