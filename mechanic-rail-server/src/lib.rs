use std::{
    ops::{Deref, DerefMut},
    ptr,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use common_server::{ConnectionStatus, ServerHandle};
use conc_util::sync::SpinLock;
use defmt::{debug, trace};
use mechanic_rail::{sensors, settings, trigger};
use tokio::sync::RwLock;
use zerocopy::FromBytes;

pub use mechanic_rail::KIND;

type SettingsClient = settings::SettingsClient<[settings::Sensor]>;
type SensorsClient = sensors::SensorsClient<[sensors::Update]>;

struct Inner<H: ServerHandle> {
    pub status: RwLock<ConnectionStatus<H>>,
    /// Is sensor data being collected
    pub collect: AtomicBool,
    pub data: SpinLock<DeviceData>,
}

pub struct DeviceData {
    /// Settings received from client
    pub settings: Option<Box<SettingsClient>>,
    /// Currently stored updates
    pub updates: Vec<sensors::Update>,
}

pub struct Connection<H: ServerHandle>(Arc<Inner<H>>);

#[derive(Debug, defmt::Format)]
pub struct NewError;

impl<H: ServerHandle> Connection<H> {
    pub async fn new(status: ConnectionStatus<H>) -> Result<Self, NewError> {
        let inner = Arc::new(Inner {
            status: RwLock::new(status),
            collect: AtomicBool::new(false),
            data: SpinLock::new(DeviceData {
                settings: None,
                updates: Vec::new(),
            }),
        });
        Ok(Self(inner))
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

    async fn status(&self) -> impl Deref<Target = ConnectionStatus<H>> {
        self.0.status.read().await
    }

    async fn status_mut(&mut self) -> impl DerefMut<Target = ConnectionStatus<H>> {
        self.0.status.write().await
    }

    async fn take(&self, kind: u32, data: &mut [u8]) -> Result<(), Self::TakeError> {
        match kind {
            settings::KIND => {
                let Ok(data) = SettingsClient::mut_from_bytes(data) else {
                    return Err(TakeError::InvalidSettings);
                };
                trace!("Received settings: {}", data);

                let new = unsafe {
                    use std::alloc;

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
                self.0.data.lock().settings = Some(new);
                Ok(())
            }
            sensors::KIND => {
                let Ok(data) = SensorsClient::mut_from_bytes(data) else {
                    return Err(TakeError::InvalidSensors);
                };
                trace!("Received sensor data: {}", data);

                if !self.0.collect.load(Ordering::Acquire) {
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
                self.0.data.lock().updates.extend(&data.updates[..size]);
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
        self.0
            .status
            .read()
            .await
            .take(trigger::TriggerServer {
                flags,
                padding: [0; 3],
            })
            .await?;
        self.0.collect.store(new, Ordering::Release);
        Ok(())
    }

    pub fn data(&self) -> impl DerefMut<Target = DeviceData> {
        self.0.data.lock()
    }
}
