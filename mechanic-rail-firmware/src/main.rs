#![no_std]
#![no_main]
#![allow(static_mut_refs)]

extern crate alloc;

use defmt::info;

use embassy_net::{IpListenEndpoint, udp::{PacketMetadata, UdpSocket}};
use embassy_time::Duration;
// panic_handler
use esp_backtrace as _;

pub use status::StatusLed;

mod client;
mod config;
mod hardware;
mod network;
mod status;
mod util;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(spawner: embassy_executor::Spawner) -> ! {
    let Some(mut hw) = hardware::new() else {
        loop {}
    };

    status::init(hw.led, hw.timer1g0);

    let Some(config) = config::read(&mut hw.flash) else {
        StatusLed::ConfigFail.set();
        loop {}
    };
    info!("Config is {}", config);
    StatusLed::Config.set();

    let Some(network) = network::connect(
        &spawner,
        config.wifi_name(),
        config.wifi_pass(),
        hw.wifi,
        hw.wifi_if,
        (hw.rng.random() as u64) << 32 | hw.rng.random() as u64,
    )
    .await
    else {
        StatusLed::NetworkFail.set();
        loop {}
    };

    hw.aes.key(&config.crypto_key);

    // SAFETY: `main` is only executed once
    let_static!(unsafe rx_meta: [PacketMetadata; 64] = [PacketMetadata::EMPTY; 64]);
    let_static!(unsafe tx_meta: [PacketMetadata; 64] = [PacketMetadata::EMPTY; 64]);
    let_static!(unsafe rx_buffer: [u8; 8192] = [0; 8192]);
    let_static!(unsafe tx_buffer: [u8; 8192] = [0; 8192]);
    let mut socket = UdpSocket::new(network, rx_meta, rx_buffer, tx_meta, tx_buffer);
    socket.bind(IpListenEndpoint { addr: None, port: config.web_port }).unwrap();

    let interval = Duration::from_millis(config.interval_ms as u64);

    let _client = client::init(spawner, config.uid, socket, hw.aes, interval);

    core::future::pending().await
}
