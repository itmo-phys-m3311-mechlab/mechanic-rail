use alloc::sync::Arc;
use defmt::{trace, warn};
use embassy_executor::Spawner;
use embassy_futures::join::join;
use embassy_net::{IpAddress, udp::UdpSocket};
use embassy_time::{Duration, Timer};

use crate::{StatusLed, hardware, network};

mod config;

pub type Client = common_client::Client<
    config::NewConnection,
    network::Socket<'static>,
    hardware::Aes<'static>,
    hardware::Crc,
    fn() -> hardware::Crc,
>;

pub fn init(
    spawner: Spawner,
    id: u32,
    socket: UdpSocket<'static>,
    aes: hardware::Aes<'static>,
    interval: Duration,
) -> Arc<Client> {
    let client = Arc::new(Client::new(
        mechanic_rail::KIND,
        id,
        network::Socket::new(socket),
        config::config(),
        aes,
        || hardware::Crc,
    ));

    // SAFETY: this function is only called once
    spawner.spawn(unsafe { discover(client.clone(), interval).unwrap_unchecked() });
    // SAFETY: this function is only called once
    spawner.spawn(unsafe { listen(client.clone()).unwrap_unchecked() });
    // SAFETY: this function is only called once
    spawner.spawn(unsafe { flush(client.clone()).unwrap_unchecked() });

    client
}

#[embassy_executor::task]
async fn discover(client: Arc<Client>, interval: Duration) -> ! {
    loop {
        trace!("Checking discovery");
        join(client.discover(), Timer::after(interval)).await;
    }
}

#[embassy_executor::task]
async fn listen(client: Arc<Client>) -> ! {
    // MTU is usually around 1500, so 4096 is more than enough
    let mut buf = [0; 4096];
    loop {
        let (len, from) = match client.send.recv_from(buf.as_mut_slice()).await {
            Ok(ok) => ok,
            Err(e) => {
                warn!("Couldn't read packet: {}", e);
                continue;
            }
        };
        let from = match from.endpoint.addr {
            IpAddress::Ipv4(ipv4) => ipv4,
        };

        if let Err(e) = client.take(from, &mut buf[..len]).await {
            warn!("Couldn't take packet: {}", e)
        };
    }
}

#[embassy_executor::task]
async fn flush(client: Arc<Client>) -> ! {
    loop {
        let connection = client.connection();
        if let Some(connection) = connection.as_ref() {
            if connection.sending() {
                StatusLed::Sending.set();
            } else {
                StatusLed::Server.set();
            }
            if let Err(e) = connection.flush().await {
                warn!("Could not flush: {}", e);
            }
        } else {
            StatusLed::DCHP.set();
        }
        drop(connection);
        Timer::after_millis(250).await;
    }
}
