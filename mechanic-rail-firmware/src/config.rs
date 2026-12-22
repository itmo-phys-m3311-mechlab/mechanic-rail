use core::mem::transmute;

use defmt::{debug, error};
use esp_hal::{Blocking, flash::Flash};

use crate::ok_or;

#[repr(C)]
pub struct Config {
    wifi_pass: [u8; 64],
    wifi_name: [u8; 32],
    pub crypto_key: [u8; 32],
    pub uid: u32,
    pub web_port: u16,
    pub interval_ms: u16,
    wifi_pass_len: u8,
    wifi_name_len: u8,
}

impl Config {
    pub const PARTITION_LABEL: &[u8] = b"flashcfg";

    pub fn wifi_name(&self) -> &[u8] {
        &self.wifi_name[..(self.wifi_name_len as usize)]
    }

    pub fn wifi_pass(&self) -> &[u8] {
        &self.wifi_pass[..(self.wifi_pass_len as usize)]
    }
}

impl defmt::Format for Config {
    fn format(&self, fmt: defmt::Formatter) {
        fn try_utf8(from: &[u8]) -> Result<&str, &[u8]> {
            str::from_utf8(from).map_err(|_| from)
        }

        let mut crypto_key = [0; 64];
        let crypto_key = unsafe {
            hex::encode_to_slice(self.crypto_key, &mut crypto_key).unwrap_unchecked();
            str::from_utf8_unchecked_mut(&mut crypto_key)
        };
        crypto_key.make_ascii_uppercase();
        
        defmt::write!(
            fmt,
            "Config {{ crypto_key: {}, uid: {}, web_port: {}, wifi_name: {}, wifi_pass: {} }}",
            crypto_key,
            self.uid,
            self.web_port,
            try_utf8(self.wifi_name()),
            try_utf8(self.wifi_pass())
        );
    }
}

#[repr(C)]
#[derive(defmt::Format)]
struct Partition {
    pub magic: u16,
    pub type_: u8,
    pub sub_type: u8,
    pub offset: u32,
    pub size: u32,
    pub label: [u8; 16],
    pub flags: u32,
}

pub fn read(flash: &mut Flash<Blocking>) -> Option<Config> {
    let mut table = [0; size_of::<Partition>() * 8 / size_of::<u32>()];
    ok_or!(flash.read(0x8000, &mut table); e => {
        error!("Could not read partition table {}", e);
        return None;
    });
    let table: [Partition; 8] = unsafe { transmute(table) };
    debug!("Partition table is {}", table);

    let mut index = 0;
    let offset = loop {
        let Some(entry) = table.get(index) else {
            error!("Config partition not found");
            return None;
        };
        if entry.label.starts_with(Config::PARTITION_LABEL) {
            break entry.offset;
        }
        index += 1
    };
    
    let mut config = [0; size_of::<Config>() / size_of::<u32>()];
    ok_or!(flash.read(offset, &mut config); e => {
        error!("Could not read partition table {}", e);
        return None;
    });

    Some(unsafe { transmute(config) })
}
