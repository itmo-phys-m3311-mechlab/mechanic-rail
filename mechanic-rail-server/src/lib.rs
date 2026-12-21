mod connection;
mod manager;

pub use connection::{Connection, DeviceData, TakeError};
pub use manager::{ConnectionManager, NewError};
pub use mechanic_rail::KIND;
