#![no_std]

use core::{
    ops::{Deref, DerefMut},
    ptr,
    sync::atomic::{AtomicBool, Ordering},
};

use alloc::{boxed::Box, vec::Vec};
use common_server::{ConnectionStatus, ServerHandle};
use conc_util::sync::SpinLock;
use defmt::{debug, trace};
use mechanic_rail::{sensors, settings, trigger};
use zerocopy::FromBytes;

pub use mechanic_rail::KIND;

extern crate alloc;

type SettingsClient = settings::SettingsClient<[settings::Sensor]>;
type SensorsClient = sensors::SensorsClient<[sensors::Update]>;

pub struct Connection<H: ServerHandle> {
    status: ConnectionStatus<H>,
    /// Is sensor data being collected
    collect: AtomicBool,
    pub data: SpinLock<DeviceData>,
}

pub struct DeviceData {
    /// Settings received from client
    pub settings: Option<Box<SettingsClient>>,
    /// Currently stored updates
    pub updates: Vec<sensors::Update>,
}

#[derive(Debug, defmt::Format)]
pub struct NewError;

impl<H: ServerHandle> Connection<H> {
    pub async fn new(status: ConnectionStatus<H>) -> Result<Self, NewError> {
        Ok(Self {
            status,
            collect: AtomicBool::new(false),
            data: SpinLock::new(DeviceData {
                settings: None,
                updates: Vec::new(),
            }),
        })
    }
}

#[derive(Debug, defmt::Format)]
pub enum TakeError {
    UnknownKind(u32),
    InvalidSensors,
    InvalidSettings,
}

impl<H: ServerHandle> common_server::Connection<H> for Connection<H> {
    type TakeError = TakeError;

    fn status(&self) -> impl Deref<Target = ConnectionStatus<H>> {
        &self.status
    }

    fn status_mut(&mut self) -> impl DerefMut<Target = ConnectionStatus<H>> {
        &mut self.status
    }

    async fn take(&self, kind: u32, data: &mut [u8]) -> Result<(), Self::TakeError> {
        match kind {
            settings::KIND => {
                let Ok(data) = SettingsClient::mut_from_bytes(data) else {
                    return Err(TakeError::InvalidSettings);
                };
                trace!("Received settings: {}", data);

                let new = unsafe {
                    use alloc::alloc;

                    let layout = alloc::Layout::for_value(data);
                    let ptr = alloc::alloc(layout);
                    if ptr.is_null() {
                        alloc::handle_alloc_error(layout);
                    }
                    ptr.copy_from_nonoverlapping(data as *const _ as *const u8, size_of_val(data));
                    let slice = ptr::slice_from_raw_parts_mut(ptr, data.sensors.len());
                    Box::from_raw(slice as *mut SettingsClient)
                };
                debug!("Updated settings: {}", *new);
                self.data.lock().settings = Some(new);
                Ok(())
            }
            sensors::KIND => {
                let Ok(data) = SensorsClient::mut_from_bytes(data) else {
                    return Err(TakeError::InvalidSensors);
                };
                trace!("Received sensor data: {}", data);

                if !self.collect.load(Ordering::Acquire) {
                    return Ok(());
                }

                let mut size = 0;
                loop {
                    match data.updates.get(size).copied() {
                        None => break,
                        Some(sensors::Update::PADDING) => break,
                        _ => size += 1,
                    }
                }

                debug!("Adding entries: {}", data.updates[..size]);
                self.data.lock().updates.extend(&data.updates[..size]);
                Ok(())
            }
            _ => Err(TakeError::UnknownKind(kind)),
        }
    }
}

impl<H: ServerHandle> Connection<H> {
    pub async fn set_collect(&self, new: bool) -> Result<(), H::Error> {
        let mut flags = trigger::Flags::default();
        flags.set_sending(new);
        self.status
            .take(trigger::TriggerServer {
                flags,
                padding: [0; 3],
            })
            .await?;
        self.collect.store(new, Ordering::Release);
        Ok(())
    }
}
