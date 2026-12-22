#![no_std]
#![no_main]

// panic_handler
use esp_backtrace as _;

mod hardware;
mod macros;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(_spawner: embassy_executor::Spawner) -> ! {
    let Some(_hw) = hardware::new() else {
        esp_hal::system::software_reset()
    };
    
    core::future::pending().await
}
