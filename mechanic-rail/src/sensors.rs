use core::borrow::Borrow;

use common::payload;
use ui_any::little_endian::{U16, U32};
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

const KIND: u32 = common::packet::RESERVED_KINDS + 2;

#[repr(C)]
#[derive(Unaligned, FromBytes, IntoBytes, KnownLayout, Immutable)]
pub struct Update {
    /// Which sensor was triggered.
    pub sensor: U16,
    /// Time passed since previous reading, in ticks.
    pub time_delta: U32,
}

#[repr(C)]
#[derive(Unaligned, FromBytes, IntoBytes, KnownLayout, Immutable)]
pub struct SensorsClient<
    U: ?Sized + Borrow<[Update]> + Unaligned + FromBytes + IntoBytes + KnownLayout + Immutable,
> {
    /// Updates, in chronological order (in and between packets).
    pub updates: U,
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
