use std::{net::SocketAddrV4, sync::Arc};

use clap::Parser;
use log::{debug, error, info};
use tokio::{
    io::{self, AsyncBufReadExt},
    sync::SetOnce,
};

mod client;
mod config;

type Cancel = Arc<SetOnce<()>>;

#[derive(Parser, Debug)]
/// Imitates a mechanic rail client.
pub struct Args {
    /// Address to listen on; also destination port to server.
    socket: SocketAddrV4,
    /// Device ID to use in connection.
    id: u32,
    /// Encryption key to use in connection.
    #[arg(value_parser = parse_hex32)]
    key: [u8; 32],
    /// Discovery interval.
    #[arg(short, long, value_parser = humantime::parse_duration, default_value = "15s")]
    time: std::time::Duration,
    /// Log level used for output.
    #[arg(short, long, default_value_t = log::LevelFilter::Trace)]
    log: log::LevelFilter,
}

fn parse_hex32(s: &str) -> Result<[u8; 32], String> {
    let mut bytes = [0u8; 32];
    hex::decode_to_slice(s, &mut bytes).map_err(|e| format!("{e}"))?;
    Ok(bytes)
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    let mut cancel = Cancel::new(SetOnce::new());

    // logger
    env_logger::builder().filter_level(args.log).init();
    defmt2log::init_from_current_exe();
    debug!("Logger set up");
    debug!("Config is {:?}", args);

    // client
    let Some(client) = client::init(
        args.id,
        args.key,
        args.socket,
        config::config(),
        args.time,
        cancel.clone(),
    )
    .await
    else {
        return;
    };
    info!("Client ready. Write commands");

    let mut reader = io::BufReader::new(io::stdin());
    loop {
        let mut line = String::new();
        match reader.read_line(&mut line).await {
            Ok(0) => break,
            Ok(_) => (),
            Err(e) => {
                error!("Could not read line: {e}");
                continue;
            }
        };
        let line = line.trim();

        if line == "flush" {
            let connection = client.connection();
            let Some(connection) = connection.as_ref() else {
                error!("Server offline");
                continue;
            };
            if let Err(e) = connection.flush().await {
                error!("Could not submit data: {e:?}");
            }
        }

        let Some((sensor, delta)) = line.split_once(' ') else {
            error!("Invalid line format");
            continue;
        };
        let sensor = match u16::from_str_radix(sensor, 10) {
            Ok(ok) => ok,
            Err(e) => {
                error!("Invalid sensor number: {e}");
                continue;
            }
        };
        let delta = match u32::from_str_radix(delta, 10) {
            Ok(ok) => ok,
            Err(e) => {
                error!("Invalid delta number: {e}");
                continue;
            }
        };
        let update = mechanic_rail::sensors::Update {
            sensor: sensor.into(),
            time_delta: delta.into(),
            padding: [0; 2],
        };

        let connection = client.connection();
        let Some(connection) = connection.as_ref() else {
            error!("Server offline");
            continue;
        };

        connection.submit(&[update]).await;
    }
    info!("Shutting down...");
    cancel.set(()).expect("others only wait");

    // wait until all cancellable tasks are done
    while let None = Arc::get_mut(&mut cancel) {
        tokio::task::yield_now().await;
    }
}
