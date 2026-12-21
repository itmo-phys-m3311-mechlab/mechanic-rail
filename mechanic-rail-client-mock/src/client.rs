use std::{
    net::{SocketAddr, SocketAddrV4},
    sync::Arc,
    time::Duration,
};

use log::{error, trace, warn};
use tokio::net::UdpSocket;

use crate::{config, Cancel};

mod cipher;
mod socket;

pub type Client = common_client::Client<
    config::NewConnection,
    socket::UdpSocket,
    cipher::Aes256,
    cipher::Crc,
    fn() -> cipher::Crc,
>;

pub async fn init(
    id: u32,
    key: [u8; 32],
    address: SocketAddrV4,
    new_conn: config::NewConnection,
    interval: Duration,
    cancel: Cancel,
) -> Option<Arc<Client>> {
    let recv = match UdpSocket::bind(address).await {
        Ok(ok) => ok,
        Err(e) => {
            error!("Could not bind to device network: {}", e);
            return None;
        }
    };

    let client = Arc::new(Client::new(
        mechanic_rail::KIND,
        id,
        socket::UdpSocket(recv),
        new_conn,
        cipher::Aes256::new(key),
        || cipher::Crc::CRC,
    ));

    discover(client.clone(), interval, cancel.clone());
    listen(client.clone(), cancel);

    Some(client)
}

fn discover(client: Arc<Client>, interval: Duration, cancel: Cancel) {
    tokio::spawn(async move {
        loop {
            trace!("Checking discovery");
            client.discover().await;
            tokio::select! {
                _ = cancel.wait() => break,
                _ = tokio::time::sleep(interval) => (),
            }
        }
    });
}

fn listen(client: Arc<Client>, cancel: Cancel) {
    tokio::spawn(async move {
        // MTU is usually around 1500, so 4096 is more than enough
        let mut buf = Box::new([0; 4096]);
        loop {
            let recv = tokio::select! {
                recv = client.send.0.recv_from(buf.as_mut_slice()) => recv,
                _ = cancel.wait() => break,
            };
            let (len, from) = match recv {
                Ok((len, SocketAddr::V4(from))) => (len, from),
                Ok((_, _)) => panic!("Non-V4 source on V4 socket"),
                Err(e) => {
                    warn!("Couldn't read packet: {e}");
                    continue;
                }
            };
            if let Err(e) = client.take(*from.ip(), &mut buf[..len]).await {
                warn!("Couldn't take packet: {e:?}")
            };
        }
    });
}
