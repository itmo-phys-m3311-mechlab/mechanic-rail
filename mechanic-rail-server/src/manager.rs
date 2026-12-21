use std::{collections::BTreeMap, ops::Deref};

use common_server::{ConnectionStatus, ServerHandle};
use tokio::sync::RwLock;

use crate::Connection;

pub struct ConnectionManager<H: ServerHandle> {
    devices: RwLock<BTreeMap<u32, Connection<H>>>,
}

#[derive(Debug, defmt::Format)]
pub struct NewError;

impl<H: ServerHandle> ConnectionManager<H> {
    pub fn new() -> Self {
        Self {
            devices: RwLock::new(BTreeMap::new()),
        }
    }

    pub async fn acquire(
        &self,
        id: u32,
        status: ConnectionStatus<H>,
    ) -> Result<Connection<H>, NewError> {
        let ret = Connection::new(status);
        self.devices.write().await.insert(id, ret.clone());
        Ok(ret)
    }

    pub async fn release(&self, id: u32, _stale: Connection<H>) {
        self.devices.write().await.remove(&id).expect("ID mismatch");
    }

    pub async fn connections(&self) -> impl Deref<Target = BTreeMap<u32, Connection<H>>> {
        self.devices.read().await
    }
}
