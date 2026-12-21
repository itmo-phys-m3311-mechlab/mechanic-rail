#![no_std]

use core::ops::{Deref, DerefMut};

use common_server::{ConnectionStatus, ServerHandle};

pub use mechanic_rail::KIND;

pub struct Connection<H: ServerHandle> {
    status: ConnectionStatus<H>,
}

#[derive(Debug, defmt::Format)]
pub struct NewError;

impl<H: ServerHandle> Connection<H> {
    pub async fn new(status: ConnectionStatus<H>) -> Result<Self, NewError> {
        Ok(Self { status })
    }
}

#[derive(Debug, defmt::Format)]
pub struct TakeError;

impl<H: ServerHandle> common_server::Connection<H> for Connection<H> {
    type TakeError = TakeError;

    fn status(&self) -> impl Deref<Target = ConnectionStatus<H>> {
        &self.status
    }

    fn status_mut(&mut self) -> impl DerefMut<Target = ConnectionStatus<H>> {
        &mut self.status
    }

    async fn take(&self, _kind: u32, _data: &mut [u8]) -> Result<(), Self::TakeError> {
        // TODO handle packet
        Ok(())
    }
}
