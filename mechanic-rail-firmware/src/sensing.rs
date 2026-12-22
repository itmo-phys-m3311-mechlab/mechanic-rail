use alloc::sync::Arc;
use defmt::info;
use esp_hal::{delay::Delay, gpio, time::Instant};
use mechanic_rail::sensors::Update;
use ui_any::little_endian::{U16, U32};

use crate::client::Client;

pub struct Serial {
    pub pin: gpio::Input<'static>,
    pub map: [U16; 8],
}

pub struct Pins<const INPUTS: usize> {
    pub load: gpio::Output<'static>,
    pub clock: gpio::Output<'static>,
    pub inputs: [Serial; INPUTS],
}

pub fn run<const INPUTS: usize>(client: Arc<Client>, mut pins: Pins<INPUTS>) -> ! {
    let delay = Delay::new();
    let mut old_data = [0u8; INPUTS];
    let mut old_time = Instant::EPOCH;
    loop {
        let new_time = Instant::now();
        pins.load.set_low();
        delay.delay_micros(5);
        pins.load.set_high();
        delay.delay_micros(5);

        let mut new_data = [0u8; INPUTS];
        for _ in 0..8 {
            for i in 0..INPUTS {
                new_data[i] = new_data[i] << 1;
                if pins.inputs[i].pin.is_high() {
                    new_data[i] += 1;
                }
            }

            pins.clock.set_high();
            delay.delay_micros(5);
            pins.clock.set_low();
            delay.delay_micros(5);
        }

        if new_data == old_data || new_data.iter().all(|x| *x == 0) {
            continue;
        }
        old_data = new_data;
        let time_delta = U32::new((new_time - old_time).as_micros() as u32);
        old_time = new_time;

        let connection = client.connection();
        let Some(connection) = connection.as_ref() else {
            continue
        };
        for i in 0..INPUTS {
            for b in 0..8 {
                if ((new_data[i] >> b) & 1) == 0 {
                    continue;
                }
                let update = Update {
                    sensor: pins.inputs[i].map[b],
                    time_delta,
                    padding: [0; 2],
                };
                info!("Update: {}", update);
                connection.submit(&[update]);
            }
        }
    }
}
