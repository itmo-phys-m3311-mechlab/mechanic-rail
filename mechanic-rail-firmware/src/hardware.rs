use defmt::error;
use esp_bootloader_esp_idf::RECLAIMED_MEMORY_SIZE;
use esp_hal::timer::timg::TimerGroup;
use esp_radio::wifi::{Interface, WifiController};

use crate::ok_or;

pub struct Hardware {
    pub wifi: WifiController<'static>,
    pub wifi_if: Interface,
}

pub fn new() -> Option<Hardware> {
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: RECLAIMED_MEMORY_SIZE);

    let sys = esp_hal::init(Default::default());
    let _rx = esp_log::init_uart_split!(sys);

    let TimerGroup {
        timer0,
        timer1: _,
        wdt: _,
        ..
    } = TimerGroup::new(sys.TIMG0);
    esp_rtos::start(timer0);

    let wifi = ok_or!(WifiController::new(sys.WIFI, Default::default()); e => {
        error!("Could not initialize WiFi: {}", e);
        return None
    });
    // SAFETY: this is the only place to create Interface
    let wifi_if = unsafe { Interface::try_station().unwrap_unchecked() };

    Some(Hardware { wifi, wifi_if })
}
