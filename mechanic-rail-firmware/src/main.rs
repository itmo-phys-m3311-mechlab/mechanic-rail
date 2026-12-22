#![no_std]
#![no_main]
#![allow(static_mut_refs)]

// panic_handler
use esp_backtrace as _;

use status::StatusLed;

mod hardware;
mod util;
mod status;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(_spawner: embassy_executor::Spawner) -> ! {
    let Some(hw) = hardware::new() else {
        esp_hal::system::software_reset()
    };

    status::init(hw.led, hw.timer1g0);
    
    core::future::pending().await
}
