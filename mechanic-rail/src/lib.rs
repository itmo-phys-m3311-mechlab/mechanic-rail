#![no_std]

/// Kind of these devices.
pub const KIND: u32 = 1;

/// Client sends it's sensor configuration when connecting.
pub mod settings;

/// Client is requested to change it's state.
pub mod trigger;

/// Client has new sensor data.
pub mod sensors;
