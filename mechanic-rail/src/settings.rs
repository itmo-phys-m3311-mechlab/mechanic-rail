use core::borrow::Borrow;

use common::payload;
use ui_any::little_endian::{U24, U32};
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

pub const KIND: u32 = common::packet::RESERVED_KINDS;

#[repr(C)]
#[derive(Unaligned, FromBytes, IntoBytes, KnownLayout, Immutable, Clone, Copy, PartialEq, Eq)]
pub struct Sensor {
    /// Sensors with the same ID measure position of the same object.
    pub object: u8,
    /// Offset, in microns.
    pub position: U24,
}

impl defmt::Format for Sensor {
    fn format(&self, fmt: defmt::Formatter) {
        defmt::write!(
            fmt,
            "Sensor {{ object: {}, position: {} }}",
            self.object,
            self.position.get()
        )
    }
}

impl Sensor {
    /// Packet length is valid if amount of sensors should be divisible by this.
    pub const BATCH: usize = 4;

    /// Not an actual value but padding used to comply with [`Self::BATCH`].
    pub const PADDING: Sensor = Sensor {
        object: 0xFF,
        position: U24::new(0xFFFFFF),
    };
}

#[repr(C)]
#[derive(Unaligned, FromBytes, IntoBytes, KnownLayout, Immutable)]
pub struct SettingsClient<
    S: ?Sized + Borrow<[Sensor]> + Unaligned + FromBytes + IntoBytes + KnownLayout + Immutable,
> {
    /// Time resolution of this device: how many ticks there are in a second.
    pub frequency: U32,
    /// Sensors installed on this device.
    pub sensors: S,
}

impl<S: ?Sized + Borrow<[Sensor]> + Unaligned + FromBytes + IntoBytes + KnownLayout + Immutable>
    defmt::Format for SettingsClient<S>
{
    fn format(&self, fmt: defmt::Formatter) {
        defmt::write!(
            fmt,
            "SettingsClient {{ frequency: {}, sensors: {} }}",
            self.frequency.get(),
            self.sensors.borrow()
        )
    }
}

impl<S: ?Sized + Borrow<[Sensor]> + Unaligned + FromBytes + IntoBytes + KnownLayout + Immutable>
    payload::Payload for SettingsClient<S>
{
    const KIND: u32 = KIND;
}
impl<E: ?Sized + Borrow<[Sensor]> + Unaligned + FromBytes + IntoBytes + KnownLayout + Immutable>
    payload::ClientPayload for SettingsClient<E>
{
}
