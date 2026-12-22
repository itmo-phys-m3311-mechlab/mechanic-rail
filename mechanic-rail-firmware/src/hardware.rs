use defmt::error;
use esp_bootloader_esp_idf::RECLAIMED_MEMORY_SIZE;
use esp_hal::{
    Blocking,
    flash::Flash,
    peripherals::{CPU_CTRL, GPIO9, GPIO10, GPIO11, GPIO12, GPIO13, GPIO14, GPIO17, GPIO18},
    rmt::Rmt,
    rng,
    timer::timg::{Timer, TimerGroup},
};
use esp_radio::wifi::{Interface, WifiController};
use esp2812rmt::Ws2812;

use crate::{let_static, ok_or};

mod aes;
mod crc;

pub use aes::Aes;
pub use crc::Crc;

pub struct Hardware {
    pub wifi: WifiController<'static>,
    pub wifi_if: Interface,
    pub flash: Flash<'static, Blocking>,
    pub led: Ws2812<'static, 1>,
    pub timer1g0: Timer<'static>,
    pub aes: Aes<'static>,
    pub rng: rng::Rng,
    pub cpu_ctrl: CPU_CTRL<'static>,
    pub pin9: GPIO9<'static>,
    pub pin10: GPIO10<'static>,
    pub pin11: GPIO11<'static>,
    pub pin12: GPIO12<'static>,
    pub pin13: GPIO13<'static>,
    pub pin14: GPIO14<'static>,
    pub pin17: GPIO17<'static>,
    pub pin18: GPIO18<'static>,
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

    let rmt = ok_or!(Rmt::new(sys.RMT, Default::default()); e => {
        error!("Could not initialize RMT: {}", e);
        return None
    });
    // SAFETY: this function is only called once
    let_static!(unsafe rmt: Rmt<'static> = rmt);

    core::mem::forget(esp_hal::aes::Aes::new(sys.AES.reborrow()));

    let flash = ok_or!(Flash::new(sys.FLASH, Default::default()); e => {
        error!("Could not initialize flash: {}", e);
        return None
    });

    Some(Hardware {
        wifi,
        // SAFETY: this is the only place to create Interface
        wifi_if: unsafe { Interface::try_station().unwrap_unchecked() },
        flash,
        led: Ws2812::<1>::new(rmt, sys.GPIO48, sys.RMT_CH0).unwrap(),
        timer1g0: timer1,
        aes: Aes(sys.AES),
        rng: rng::Rng::new(),
        cpu_ctrl: sys.CPU_CTRL,
        pin9: sys.GPIO9,
        pin10: sys.GPIO10,
        pin11: sys.GPIO11,
        pin12: sys.GPIO12,
        pin13: sys.GPIO13,
        pin14: sys.GPIO14,
        pin17: sys.GPIO17,
        pin18: sys.GPIO18,
    })
}
