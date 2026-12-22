use defmt::error;
use esp_bootloader_esp_idf::RECLAIMED_MEMORY_SIZE;
use esp_hal::{
    rmt::Rmt,
    timer::timg::{Timer, TimerGroup},
};
use esp_radio::wifi::{Interface, WifiController};
use esp2812rmt::Ws2812;

use crate::{let_static, ok_or};

pub struct Hardware {
    pub wifi: WifiController<'static>,
    pub wifi_if: Interface,
    pub led: Ws2812<'static, 1>,
    pub timer1g0: Timer<'static>,
}

pub fn new() -> Option<Hardware> {
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: RECLAIMED_MEMORY_SIZE);

    let sys = esp_hal::init(Default::default());
    let _rx = esp_log::init_uart_split!(sys);

    let TimerGroup {
        timer0,
        timer1,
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

    let rmt = ok_or!(Rmt::new(sys.RMT, Default::default()); e => {
        error!("Could not initialize RMT: {}", e);
        return None
    });
    // SAFETY: this function is only called once
    let_static!(unsafe rmt: Rmt<'static> = rmt);

    let led = Ws2812::<1>::new(rmt, sys.GPIO48, sys.RMT_CH0).unwrap();

    Some(Hardware {
        wifi,
        wifi_if,
        led,
        timer1g0: timer1,
    })
}
