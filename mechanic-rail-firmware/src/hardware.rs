use esp_bootloader_esp_idf::RECLAIMED_MEMORY_SIZE;
use esp_hal::timer::timg::TimerGroup;

pub struct Hardware {}

pub fn new() -> Hardware {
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

    Hardware {}
}
