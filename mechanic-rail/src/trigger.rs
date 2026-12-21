use bitfield::bitfield;
use common::payload;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

pub const KIND: u32 = common::packet::RESERVED_KINDS + 1;

bitfield! {
    #[repr(C)]
    #[derive(Unaligned, FromBytes, IntoBytes, KnownLayout, Immutable, defmt::Format, Default)]
    pub struct Flags(u8);
    /// Whether client should send its updates.
    pub get_sending, set_sending: 0;
}

#[repr(C)]
#[derive(Unaligned, FromBytes, IntoBytes, KnownLayout, Immutable, defmt::Format)]
pub struct TriggerServer {
    /// Specifies various settings.
    pub flags: Flags,
    /// Making the whole packet 16 bytes long.
    pub padding: [u8; 3],
}
impl payload::Payload for TriggerServer {
    const KIND: u32 = KIND;
}
impl payload::ServerPayload for TriggerServer {}
