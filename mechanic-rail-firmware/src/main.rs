#![no_std]
#![no_main]
#![allow(static_mut_refs)]

use defmt::info;

// panic_handler
use esp_backtrace as _;

pub use status::StatusLed;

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

    let Some(_network) = network::connect(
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

    core::future::pending().await
}
