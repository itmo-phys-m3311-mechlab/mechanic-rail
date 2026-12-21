use core::borrow::Borrow;

use common::payload;
use ui_any::little_endian::{U24, U32};
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

const KIND: u32 = common::packet::RESERVED_KINDS;

#[repr(C)]
#[derive(Unaligned, FromBytes, IntoBytes, KnownLayout, Immutable, Clone)]
pub struct Sensor {
    /// Sensors with the same ID measure position of the same object.
    pub object: u8,
    /// Offset, in microns.
    pub position: U24,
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
    payload::Payload for SettingsClient<S>
{
    const KIND: u32 = KIND;
}
impl<E: ?Sized + Borrow<[Sensor]> + Unaligned + FromBytes + IntoBytes + KnownLayout + Immutable>
    payload::ClientPayload for SettingsClient<E>
{
}
