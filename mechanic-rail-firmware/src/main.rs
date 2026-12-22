#![no_std]
#![no_main]
#![allow(static_mut_refs)]

use defmt::info;

// panic_handler
use esp_backtrace as _;

use status::StatusLed;

mod config;
mod hardware;
mod status;
mod util;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(_spawner: embassy_executor::Spawner) -> ! {
    let Some(mut hw) = hardware::new() else {
        loop {}
    };

    status::init(hw.led, hw.timer1g0);

    let Some(config) = config::read(&mut hw.flash) else {
        StatusLed::ConfigFail.set();
        loop {}
    };
    info!("Config is {}", config);

    core::future::pending().await
}
