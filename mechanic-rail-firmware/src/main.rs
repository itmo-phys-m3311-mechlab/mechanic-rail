#![no_std]
#![no_main]
#![allow(static_mut_refs)]

extern crate alloc;

use defmt::info;

use embassy_net::{
    IpListenEndpoint,
    udp::{PacketMetadata, UdpSocket},
};
use embassy_time::Duration;
// panic_handler
use esp_backtrace as _;

use esp_hal::{
    gpio::{Input, InputConfig, Level, Output, OutputConfig},
    system::Stack,
};
pub use status::StatusLed;

use crate::sensing::{Pins, Serial};

mod client;
mod config;
mod hardware;
mod network;
mod sensing;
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
    socket
        .bind(IpListenEndpoint {
            addr: None,
            port: config.web_port,
        })
        .unwrap();

    let interval = Duration::from_millis(config.interval_ms as u64);

    let client = client::init(spawner, config.uid, socket, hw.aes, interval);

    let_static!(unsafe stack: Stack<8192> = Stack::new());

    let pins = Pins {
        load: Output::new(hw.pin17, Level::High, OutputConfig::default()),
        clock: Output::new(hw.pin18, Level::Low, OutputConfig::default()),
        inputs: [
            Serial {
                pin: Input::new(hw.pin9, InputConfig::default()),
                map: [
                    0x07.into(),
                    0x06.into(),
                    0x05.into(),
                    0x04.into(),
                    0x03.into(),
                    0x02.into(),
                    0x01.into(),
                    0x00.into(),
                ],
            },
            Serial {
                pin: Input::new(hw.pin10, InputConfig::default()),
                map: [
                    0x0F.into(),
                    0x0E.into(),
                    0x0D.into(),
                    0x0C.into(),
                    0x0B.into(),
                    0x0A.into(),
                    0x09.into(),
                    0x08.into(),
                ],
            },
            Serial {
                pin: Input::new(hw.pin11, InputConfig::default()),
                map: [
                    0xF1.into(),
                    0xF1.into(),
                    0xF1.into(),
                    0xF1.into(),
                    0x13.into(),
                    0x12.into(),
                    0x11.into(),
                    0x10.into(),
                ],
            },
            Serial {
                pin: Input::new(hw.pin12, InputConfig::default()),
                map: [
                    0x1B.into(),
                    0x1A.into(),
                    0x19.into(),
                    0x18.into(),
                    0x17.into(),
                    0x16.into(),
                    0x15.into(),
                    0x14.into(),
                ],
            },
            Serial {
                pin: Input::new(hw.pin13, InputConfig::default()),
                map: [
                    0x23.into(),
                    0x22.into(),
                    0x21.into(),
                    0x20.into(),
                    0x1F.into(),
                    0x1E.into(),
                    0x1D.into(),
                    0x1C.into(),
                ],
            },
            Serial {
                pin: Input::new(hw.pin14, InputConfig::default()),
                map: [
                    0xF2.into(),
                    0xF2.into(),
                    0xF2.into(),
                    0xF2.into(),
                    0x27.into(),
                    0x26.into(),
                    0x25.into(),
                    0x24.into(),
                ],
            },
        ],
    };

    esp_rtos::start_second_core(hw.cpu_ctrl, stack, move || sensing::run(client, pins));
    core::future::pending().await
}
