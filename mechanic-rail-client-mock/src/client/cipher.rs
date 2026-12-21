use aes::cipher::{BlockCipherDecrypt as _, BlockCipherEncrypt as _, KeyInit as _};
use common::cipher;

pub struct Aes256([u8; 32]);

impl Aes256 {
    pub fn new(key: [u8; 32]) -> Self {
        Self(key)
    }
}

impl cipher::Aes for Aes256 {
    fn encrypt(&self) -> impl cipher::AesEncrypt {
        Aes256Enc(aes::Aes256Enc::new((&self.0).into()))
    }

    fn decrypt(&self) -> impl cipher::AesDecrypt {
        Aes256Dec(aes::Aes256Dec::new((&self.0).into()))
    }
}

struct Aes256Enc(aes::Aes256Enc);

impl cipher::AesEncrypt for Aes256Enc {
    fn run(&mut self, mut block: [u8; 16]) -> [u8; 16] {
        self.0.encrypt_block((&mut block).into());
        block
    }
}

struct Aes256Dec(aes::Aes256Dec);

impl cipher::AesDecrypt for Aes256Dec {
    fn run(&mut self, mut block: [u8; 16]) -> [u8; 16] {
        self.0.decrypt_block((&mut block).into());
        block
    }
}

#[derive(Clone)]
pub struct Crc(&'static crc::Crc<u32>);

impl Crc {
    pub const CRC: Self = {
        const CRC: crc::Crc<u32> = crc::Crc::<u32>::new(&crc::CRC_32_BZIP2);
        Self(&CRC)
    };
}

impl cipher::Crc for Crc {
    fn get(&mut self, data: &[u8]) -> u32 {
        self.0.checksum(data)
    }
}
