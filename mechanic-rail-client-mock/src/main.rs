use std::net::SocketAddrV4;

use clap::Parser;
use log::{debug, info};

mod client;
mod config;
mod ctrlc;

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
    let ctrlc = ctrlc::CtrlC::new();

    // logger
    env_logger::builder().filter_level(args.log).init();
    defmt2log::init_from_current_exe();
    debug!("Logger set up");
    debug!("Config is {:?}", args);

    // client
    let Some(_client) = client::init(
        args.id,
        args.key,
        args.socket,
        config::config(),
        args.time,
        ctrlc.clone(),
    )
    .await
    else {
        return;
    };
    info!("Client ready");

    // done
    ctrlc.wait().await;
    info!("Shutting down...");
}
