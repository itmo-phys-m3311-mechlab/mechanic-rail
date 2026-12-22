use defmt::error;
use esp_bootloader_esp_idf::RECLAIMED_MEMORY_SIZE;
use esp_hal::{
    Blocking,
    flash::Flash,
    rmt::Rmt,
    rng,
    timer::timg::{Timer, TimerGroup},
};
use esp_radio::wifi::{Interface, WifiController};
use esp2812rmt::Ws2812;

use crate::{let_static, ok_or};

mod aes;
mod crc;

pub struct Hardware {
    pub wifi: WifiController<'static>,
    pub wifi_if: Interface,
    pub flash: Flash<'static, Blocking>,
    pub led: Ws2812<'static, 1>,
    pub timer1g0: Timer<'static>,
    pub aes: aes::Aes<'static>,
    pub crc: crc::Crc,
    pub rng: rng::Rng,
}

pub fn new() -> Option<Hardware> {
    esp_alloc::heap_allocator!(#[esp_hal::ram(reclaimed)] size: RECLAIMED_MEMORY_SIZE);

    let clock = esp_hal::clock::CpuClock::max();
    let config = esp_hal::Config::default().with_cpu_clock(clock);
    let mut sys = esp_hal::init(config);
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

    core::mem::forget(esp_hal::aes::Aes::new(sys.AES.reborrow()));
    let aes = aes::Aes(sys.AES);

    let flash = ok_or!(Flash::new(sys.FLASH, Default::default()); e => {
        error!("Could not initialize flash: {}", e);
        return None
    });

    Some(Hardware {
        wifi,
        wifi_if,
        flash,
        led,
        timer1g0: timer1,
        aes,
        crc: crc::Crc,
        rng: rng::Rng::new(),
    })
}
