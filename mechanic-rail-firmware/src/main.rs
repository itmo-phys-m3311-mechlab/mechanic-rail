#![no_std]
#![no_main]

// panic_handler
use esp_backtrace as _;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_hal::main]
fn main() -> ! {
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: esp_bootloader_esp_idf::RECLAIMED_MEMORY_SIZE);
    let peripherals = esp_hal::init(Default::default());
    esp_log::init_uart!(peripherals);
    loop {}
}
