use core::{net::{Ipv4Addr, SocketAddrV4}, ops::{Deref, DerefMut}};

use embassy_net::udp::{SendError, UdpSocket};

use crate::util::AssertSendSync;

pub struct Socket<'a>(AssertSendSync<UdpSocket<'a>>);

impl<'a> common::io::TakePacket for Socket<'a> {
    type Error = SendError;

    fn take(
        &self,
        to: Ipv4Addr,
        data: &[u8],
    ) -> impl Future<Output = Result<(), Self::Error>> + Send {
        let body = async move {
            let port = self.0.endpoint().port;
            self.0.send_to(data, SocketAddrV4::new(to, port)).await
        };
        // SAFETY: there are no threads to share over
        unsafe { AssertSendSync::new(body) }
    }
}

impl<'a> Socket<'a> {
    pub fn new(socket: UdpSocket<'a>) -> Self {
        // SAFETY: there are no threads to share over
        Self(unsafe { AssertSendSync::new(socket) })
    }
}

impl<'a> Deref for Socket<'a> {
    type Target = UdpSocket<'a>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'a> DerefMut for Socket<'a> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
