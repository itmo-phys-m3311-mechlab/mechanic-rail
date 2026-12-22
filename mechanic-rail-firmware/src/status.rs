use core::{
    hint::unreachable_unchecked,
    mem::MaybeUninit,
    sync::atomic::{AtomicU8, Ordering},
};

use esp_hal::{
    Blocking,
    interrupt::{InterruptHandler, Priority::Priority1},
    time::Duration,
    timer::{PeriodicTimer, timg::Timer},
};
use esp2812rmt::{Rgb, Ws2812};

// Bit 0 - is blinking
// Bit 1..6 - color
// Bit 7 - disabled if blinking
static STATUS: AtomicU8 = AtomicU8::new(StatusLed::Init as u8);

#[repr(u8)]
#[derive(Clone, Copy)]
pub enum StatusLed {
    Init = 0,
    ConfigFail = 1,
    Config = 2,
    NetworkFail = 3,
    WiFi = 4,
    NoWiFi = 5,
    Server = 6,
    DCHP = 7,
    Sending = 8,
    // coordinate with color selection in `interrupt`
}

impl StatusLed {
    pub fn set(&self) {
        STATUS.store(*self as u8, Ordering::Release);
    }
}

static mut LED: MaybeUninit<Ws2812<'static, 1>> = MaybeUninit::uninit();
static mut TIMER: MaybeUninit<PeriodicTimer<'static, Blocking>> = MaybeUninit::uninit();

const INTERVAL: Duration = Duration::from_millis(500);

pub fn init(led: Ws2812<'static, 1>, timer: Timer<'static>) {
    // SAFETY: only accessed by interrupt which is initialized later
    let timer = unsafe {
        LED.write(led);
        TIMER.write(PeriodicTimer::new(timer))
    };
    timer.set_interrupt_handler(InterruptHandler::new(interrupt, Priority1));
    timer.listen();
    let _ = timer.start(INTERVAL);
}

extern "C" fn interrupt() {
    // SAFETY: were initialized in `init`
    let (led, timer) = unsafe { (LED.assume_init_mut(), TIMER.assume_init_mut()) };

    timer.clear_interrupt();
    let _ = timer.start(INTERVAL);

    let status = STATUS.fetch_xor(0x80, Ordering::AcqRel);

    let color = if status & 0x81 == 0x81 {
        Rgb::rgb(0x000000)
    } else {
        match (status & 0x7F) >> 1 {
            0 => Rgb::rgb(0xFF0000),
            1 => Rgb::rgb(0x0000FF),
            2 => Rgb::rgb(0xFF00FF),
            3 => Rgb::rgb(0x00FF00),
            4 => Rgb::rgb(0xFFFFFF),
            // SAFETY: coordinated with `StatusLed`
            _ => unsafe { unreachable_unchecked() },
        }
    };
    let _ = led.write(&[color]);
}
