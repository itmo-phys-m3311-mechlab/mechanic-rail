use mechanic_rail::settings::Sensor;
use ui_any::little_endian::U24;

pub type NewConnection = mechanic_rail_client::NewConnection::<40, 128>;

/// Sensor arrangement used in the first prototype.
pub const fn config() -> NewConnection {
    NewConnection {
        frequency: 1_000_000,
        sensors: [
            Sensor { object: 1, position: U24::new( 75000) },
            Sensor { object: 1, position: U24::new( 25000) },
            Sensor { object: 1, position: U24::new(125000) },
            Sensor { object: 1, position: U24::new(175000) },
            Sensor { object: 1, position: U24::new(225000) },
            Sensor { object: 1, position: U24::new(275000) },
            Sensor { object: 1, position: U24::new(325000) },
            Sensor { object: 1, position: U24::new(375000) },
            Sensor { object: 1, position: U24::new(425000) },
            Sensor { object: 1, position: U24::new(475000) },
            Sensor { object: 1, position: U24::new(525000) },
            Sensor { object: 1, position: U24::new(575000) },
            Sensor { object: 1, position: U24::new(625000) },
            Sensor { object: 1, position: U24::new(675000) },
            Sensor { object: 1, position: U24::new(725000) },
            Sensor { object: 1, position: U24::new(775000) },
            Sensor { object: 1, position: U24::new(825000) },
            Sensor { object: 1, position: U24::new(875000) },
            Sensor { object: 1, position: U24::new(925000) },
            Sensor { object: 1, position: U24::new(975000) },
            Sensor { object: 2, position: U24::new(975000) },
            Sensor { object: 2, position: U24::new(925000) },
            Sensor { object: 2, position: U24::new(875000) },
            Sensor { object: 2, position: U24::new(825000) },
            Sensor { object: 2, position: U24::new(775000) },
            Sensor { object: 2, position: U24::new(725000) },
            Sensor { object: 2, position: U24::new(675000) },
            Sensor { object: 2, position: U24::new(625000) },
            Sensor { object: 2, position: U24::new(575000) },
            Sensor { object: 2, position: U24::new(525000) },
            Sensor { object: 2, position: U24::new(475000) },
            Sensor { object: 2, position: U24::new(425000) },
            Sensor { object: 2, position: U24::new(375000) },
            Sensor { object: 2, position: U24::new(325000) },
            Sensor { object: 2, position: U24::new(275000) },
            Sensor { object: 2, position: U24::new(225000) },
            Sensor { object: 2, position: U24::new(175000) },
            Sensor { object: 2, position: U24::new(125000) },
            Sensor { object: 2, position: U24::new( 75000) },
            Sensor { object: 2, position: U24::new( 25000) },
        ],
    }
}
