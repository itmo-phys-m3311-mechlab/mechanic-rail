use core::borrow::Borrow;

use common::payload;
use ui_any::little_endian::{U16, U32};
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

pub const KIND: u32 = common::packet::RESERVED_KINDS + 2;

#[repr(C)]
#[derive(Unaligned, FromBytes, IntoBytes, KnownLayout, Immutable, Clone, Copy, PartialEq, Eq)]
pub struct Update {
    /// Which sensor was triggered.
    pub sensor: U16,
    /// Time passed since previous reading, in ticks.
    pub time_delta: U32,
    /// Making one entry 8 bytes long.
    pub padding: [u8; 2],
}

impl defmt::Format for Update {
    fn format(&self, fmt: defmt::Formatter) {
        defmt::write!(
            fmt,
            "Update {{ sensor: {}, time_delta: {}, padding: {} }}",
            self.sensor.get(),
            self.time_delta.get(),
            self.padding
        )
    }
}

impl Update {
    /// Packet length is valid if amount of updates is divisible by this.
    pub const BATCH: usize = 2;

    /// Not an actual value but padding used to comply with [`Self::BATCH`].
    pub const PADDING: Update = Update {
        sensor: U16::new(0xFFFF),
        time_delta: U32::new(0xFFFFFFFF),
        padding: [0xFF; 2],
    };
}

#[repr(C)]
#[derive(Unaligned, FromBytes, IntoBytes, KnownLayout, Immutable)]
pub struct SensorsClient<
    U: ?Sized + Borrow<[Update]> + Unaligned + FromBytes + IntoBytes + KnownLayout + Immutable,
> {
    /// Making total header 16 bytes long.
    pub padding: [u8; 4],
    /// Updates, in chronological order (in and between packets).
    pub updates: U,
}

impl<U: ?Sized + Borrow<[Update]> + Unaligned + FromBytes + IntoBytes + KnownLayout + Immutable>
    defmt::Format for SensorsClient<U>
{
    fn format(&self, fmt: defmt::Formatter) {
        defmt::write!(
            fmt,
            "SensorsClient {{ padding: {}, updates: {} }}",
            self.padding,
            self.updates.borrow()
        )
    }
}

impl<U: ?Sized + Borrow<[Update]> + Unaligned + FromBytes + IntoBytes + KnownLayout + Immutable>
    payload::Payload for SensorsClient<U>
{
    const KIND: u32 = KIND;
}
impl<U: ?Sized + Borrow<[Update]> + Unaligned + FromBytes + IntoBytes + KnownLayout + Immutable>
    payload::ClientPayload for SensorsClient<U>
{
}
