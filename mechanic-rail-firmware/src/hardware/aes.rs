use common::cipher;
use esp_hal::peripherals::AES;

pub struct Aes<'a>(pub AES<'a>);

impl<'a> Aes<'a> {
    pub fn new(aes: AES<'a>) -> Self {
        Self(aes)
    }

    pub fn key(&mut self, key: &[u8; 32]) {
        let reg = self.0.register_block();
        for (i, chunk) in key.chunks_exact(4).enumerate() {
            let word = u32::from_ne_bytes(chunk.try_into().unwrap());
            reg.key(i).write(|w| w.set(word));
        }
    }

    fn process(&self, block: [u8; 16]) -> [u8; 16] {
        let reg = self.0.register_block();
        for (i, chunk) in block.chunks_exact(4).enumerate() {
            let word = u32::from_ne_bytes(chunk.try_into().unwrap());
            reg.text_in(i).write(|w| w.set(word));
        }

        reg.trigger().write(|w| w.trigger().set_bit());
        while reg.state().read().state().bits() != 0 {
            core::hint::spin_loop();
        }

        let mut out = [0xBAu8; 16];
        for (i, chunk) in out.chunks_exact_mut(4).enumerate() {
            let word = reg.text_out(i).read().bits();
            chunk.copy_from_slice(&word.to_ne_bytes());
        }
        out
    }
}

impl<'a> cipher::Aes for Aes<'a> {
    fn encrypt(&self) -> impl cipher::AesEncrypt {
        const MODE_ENC256: u32 = 2;
        self.0
            .register_block()
            .mode()
            .write(|w| unsafe { w.bits(MODE_ENC256) });
        self
    }

    fn decrypt(&self) -> impl cipher::AesDecrypt {
        const MODE_DEC256: u32 = 6;
        self.0
            .register_block()
            .mode()
            .write(|w| unsafe { w.bits(MODE_DEC256) });
        self
    }
}

impl<'a> cipher::AesEncrypt for &Aes<'a> {
    fn run(&mut self, block: [u8; 16]) -> [u8; 16] {
        self.process(block)
    }
}

impl<'a> cipher::AesDecrypt for &Aes<'a> {
    fn run(&mut self, block: [u8; 16]) -> [u8; 16] {
        self.process(block)
    }
}
