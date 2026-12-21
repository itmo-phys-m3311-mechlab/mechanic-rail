use std::fmt;

pub struct UdpSocket(pub tokio::net::UdpSocket);

pub struct IoError(std::io::Error);

impl fmt::Debug for IoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

impl fmt::Display for IoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl defmt::Format for IoError {
    fn format(&self, fmt: defmt::Formatter) {
        defmt::Debug2Format(&self.0).format(fmt);
    }
}

impl common::io::TakePacket for UdpSocket {
    type Error = IoError;

    async fn take(&self, to: std::net::Ipv4Addr, data: &[u8]) -> Result<(), Self::Error> {
        let port = self.0.local_addr().map_err(IoError)?.port();
        self.0
            .send_to(data, (to, port))
            .await
            .map(drop)
            .map_err(IoError)
    }
}
