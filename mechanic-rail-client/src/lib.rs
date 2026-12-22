#![no_std]

use core::{
    ops::{Deref, DerefMut},
    sync::atomic::{AtomicBool, Ordering},
};

use common::payload::Payload;
use common_client::{ClientHandle, ConnectionStatus};
use conc_util::sync::SpinLock;
use defmt::{debug, trace};
use mechanic_rail::{
    sensors::{SensorsClient, Update},
    settings::{Sensor, SettingsClient},
    trigger::TriggerServer,
};
use zerocopy::FromBytes;

pub use mechanic_rail::KIND;

pub struct NewConnection<const SENSORS: usize, const READINGS: usize> {
    /// Time resolution of this device: how many ticks there are in a second.
    pub frequency: u32,
    /// Sensors installed on this device.
    pub sensors: [Sensor; SENSORS],
}

impl<const SENSORS: usize, const READINGS: usize> common_client::NewConnection
    for NewConnection<SENSORS, READINGS>
{
    type Error<H: ClientHandle> = H::Error;
    type Output<H: ClientHandle> = Connection<READINGS, H>;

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

        Ok(Connection {
            status,
            sending: AtomicBool::new(false),
            buffer: SpinLock::new(UpdateBuffer {
                size: 0,
                data: [Update::PADDING; READINGS],
            }),
        })
    }
}

pub struct UpdateBuffer<const READINGS: usize> {
    pub size: usize,
    pub data: [Update; READINGS],
}

pub struct Connection<const READINGS: usize, H: ClientHandle> {
    status: ConnectionStatus<H>,
    /// Whether to store and send incoming updates.
    sending: AtomicBool,
    /// Stored readings, ready to be sent.
    buffer: SpinLock<UpdateBuffer<READINGS>>,
}

#[derive(Debug, defmt::Format)]
pub enum TakeError {
    UnknownKind(u32),
    InvalidTriggerPayload,
}

impl<const READINGS: usize, H: ClientHandle> common_client::Connection<H>
    for Connection<READINGS, H>
{
    type TakeError = TakeError;

    async fn status(&self) -> impl Deref<Target = ConnectionStatus<H>> {
        &self.status
    }

    async fn status_mut(&mut self) -> impl DerefMut<Target = ConnectionStatus<H>> {
        &mut self.status
    }

    async fn take(&self, kind: u32, data: &mut [u8]) -> Result<(), Self::TakeError> {
        match kind {
            TriggerServer::KIND => {
                let Ok(payload) = TriggerServer::mut_from_bytes(data) else {
                    return Err(TakeError::InvalidTriggerPayload);
                };
                trace!("Got trigger packet: {}", payload);
                debug!("Is sending now: {}", payload.flags.get_sending());
                self.sending
                    .store(payload.flags.get_sending(), Ordering::Release);
                Ok(())
            }
            _ => Err(TakeError::UnknownKind(kind)),
        }
    }
}

impl<const READINGS: usize, H: ClientHandle> Connection<READINGS, H> {
    /// Add new readings to the buffer.
    pub async fn submit(&self, updates: &[Update]) {
        if !self.sending.load(Ordering::Acquire) {
            trace!("Not submitting: disabled");
            return;
        }

        let mut buffer = self.buffer.lock();
        let UpdateBuffer { size, data } = &mut *buffer;
        // trim to fit (nothing should be missed if buffer is flushed frequently)
        let trim = updates.len().min(READINGS - *size);
        trace!("Submitting {} out of {}", trim, updates);
        let updates = &updates[..trim];
        // push
        data[*size..*size + trim].copy_from_slice(updates);
        *size += updates.len();
    }

    /// Submit all stored readings.
    pub async fn flush(&self) -> Result<(), H::Error> {
        if !self.sending.load(Ordering::Acquire) {
            trace!("Not flushing: disabled");
            return Ok(());
        }

        let mut buffer = self.buffer.lock();
        let UpdateBuffer { size, data } = &mut *buffer;
        if *size == 0 {
            return Ok(());
        }
        trace!("Flushing: {}", &data[..*size]);

        // TODO: putting only actual updates is obviously much more
        // space efficient but that requires dynamic sizing
        let output = SensorsClient {
            padding: [0; 4],
            updates: *data,
        };
        data[..*size].fill(Update::PADDING);
        *size = 0;
        drop(buffer);

        self.status.take(output).await
    }

    /// Whether to store and send incoming updates.
    pub fn sending(&self) -> bool {
        self.sending.load(Ordering::Acquire)
    }
}
