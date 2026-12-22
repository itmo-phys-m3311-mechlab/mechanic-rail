use common::cipher;

pub struct Crc;

impl cipher::Crc for Crc {
    fn get(&mut self, data: &[u8]) -> u32 {
        esp_hal::rom::crc::crc32_be(0, data)
    }
}
