#![no_std]

use core::ops::{Deref, DerefMut};

use common::payload::Payload;
use common_client::{ClientHandle, ConnectionStatus};
use mechanic_rail::{
    settings::{Sensor, SettingsClient},
    trigger::TriggerServer,
};
use zerocopy::FromBytes;

pub struct NewConnection<const SENSORS: usize> {
    /// Time resolution of this device: how many ticks there are in a second.
    pub frequency: u32,
    /// Sensors installed on this device.
    pub sensors: [Sensor; SENSORS],
}

impl<const SENSORS: usize> common_client::NewConnection for NewConnection<SENSORS> {
    type Error<H: ClientHandle> = H::Error;
    type Output<H: ClientHandle> = Connection<H>;

    async fn new<H: ClientHandle>(
        &self,
        status: ConnectionStatus<H>,
    ) -> Result<Self::Output<H>, Self::Error<H>> {
        // send our configuration to the server
        status
            .take(SettingsClient {
                frequency: self.frequency.into(),
                sensors: self.sensors.clone(),
            })
            .await?;

        Ok(Connection { status })
    }
}

pub struct Connection<H: ClientHandle> {
    status: ConnectionStatus<H>,
}

#[derive(Debug)]
pub enum TakeError {
    UnknownKind(u32),
    InvalidTriggerPayload,
}

impl<H: ClientHandle> common_client::Connection<H> for Connection<H> {
    type TakeError = TakeError;

    fn status(&self) -> impl Deref<Target = ConnectionStatus<H>> {
        &self.status
    }

    fn status_mut(&mut self) -> impl DerefMut<Target = ConnectionStatus<H>> {
        &mut self.status
    }

    async fn take(&self, kind: u32, data: &mut [u8]) -> Result<(), Self::TakeError> {
        match kind {
            TriggerServer::KIND => {
                let Ok(_payload) = TriggerServer::mut_from_bytes(data) else {
                    return Err(TakeError::InvalidTriggerPayload);
                };
                // TODO: payload.flags.get_sending();
                Ok(())
            }
            _ => Err(TakeError::UnknownKind(kind)),
        }
    }
}
