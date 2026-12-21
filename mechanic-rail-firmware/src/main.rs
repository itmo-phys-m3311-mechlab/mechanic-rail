#![no_std]
#![no_main]

// panic_handler
use esp_backtrace as _;

mod hardware;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_rtos::main]
async fn main(_spawner: embassy_executor::Spawner) -> ! {
    let _hw = hardware::new();
    
    core::future::pending().await
}
