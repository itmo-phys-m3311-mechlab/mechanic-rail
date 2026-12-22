use defmt::{error, info, warn};
use embassy_executor::Spawner;
use embassy_futures::{join::join, select::select};
use embassy_net::{StackResources, Stack};
use embassy_time::Timer;
use esp_radio::wifi::{
    AuthenticationMethodConfig::WpaWpa2Personal, Config, Interface, Password, Ssid, WifiController,
    sta::StationConfig,
};

use crate::{StatusLed, let_static};

mod socket;
pub use socket::Socket;

pub async fn connect(
    spawner: &Spawner,
    wifi_name: &[u8],
    wifi_pass: &[u8],
    mut wifi: WifiController<'static>,
    wifi_if: Interface,
    seed: u64,
) -> Option<Stack<'static>> {
    // SAFETY: length validated in `config`
    let name = unsafe { Ssid::try_from(wifi_name).unwrap_unchecked() };
    // SAFETY: length validated in `config`
    let pass = unsafe { Password::try_from(wifi_pass).unwrap_unchecked() };

    let config = StationConfig::default()
        .with_ssid(name)
        .with_authentication(WpaWpa2Personal(pass));

    if let Err(e) = wifi.set_config(&Config::Station(config)) {
        error!("Could not set WiFi config: {}", e);
        return None;
    }
    StatusLed::NoWiFi.set();

    // SAFETY: this function is only called once
    let_static!(unsafe resources: StackResources<3> = StackResources::new());
    let (stack, runner) = embassy_net::new(
        wifi_if,
        embassy_net::Config::dhcpv4(Default::default()),
        resources,
        seed,
    );

    // SAFETY: this function is only called once
    spawner.spawn(unsafe { run_connection(wifi).unwrap_unchecked() });
    // SAFETY: this function is only called once
    spawner.spawn(unsafe { run_stack(runner).unwrap_unchecked() });
    // SAFETY: this function is only called once
    spawner.spawn(unsafe { run_status(stack).unwrap_unchecked() });

    Some(stack)
}

#[embassy_executor::task]
async fn run_status(stack: Stack<'static>) {
    loop {
        if stack.is_config_up() {
            StatusLed::DCHP.set();
        } else if stack.is_link_up() {
            StatusLed::WiFi.set();
        } else {
            StatusLed::NoWiFi.set();
        }
        let wait_down = select(stack.wait_config_down(), stack.wait_link_down());
        join(wait_down, Timer::after_secs(5)).await;
    }
}

#[embassy_executor::task]
async fn run_connection(mut wifi: WifiController<'static>) {
    loop {
        if let Err(e) = wifi.connect_async().await {
            warn!("Could not connect to wifi: {}", e);
            continue;
        }
        info!("Connected to WiFi");
        let _ = wifi.wait_for_disconnect_async().await;
        warn!("Lost WiFi connection");
    }
}

#[embassy_executor::task]
async fn run_stack(mut runner: embassy_net::Runner<'static, Interface>) {
    runner.run().await
}
