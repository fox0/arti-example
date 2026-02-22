// https://github.com/zydou/arti/blob/main/crates/arti-client/examples/readme-with-report.rs

// apt install libsqlite3-dev

use anyhow::Result;
use arti_client::TorClient;
use arti_client::config::TorClientConfig;
use arti_client::config::TorClientConfigBuilder;
use arti_client::config::BridgeConfigBuilder;

#[tokio::main]
async fn main() -> Result<()> {
    // RUST_LOG=debug
    tracing_subscriber::fmt::init();

    // The client config includes things like where to store persistent Tor network state.
    // The defaults provided are the same as the Arti standalone application, and save data
    // to a conventional place depending on operating system (for example, ~/.local/share/arti
    // on Linux platforms)
    // let cfg = TorClientConfig::default();

    let mut builder = TorClientConfig::builder();

    // const BRIDGE1_LINE: &str = "Bridge snowflake 192.0.2.3:80 2B280B23E1107BB62ABFC40DDCC8824814F80A72 fingerprint=2B280B23E1107BB62ABFC40DDCC8824814F80A72 url=https://snowflake-broker.torproject.net.global.prod.fastly.net/ front=cdn.sstatic.net ice=stun:stun.l.google.com:19302,stun:stun.antisip.com:3478,stun:stun.bluesip.net:3478,stun:stun.dus.net:3478,stun:stun.epygi.com:3478,stun:stun.sonetel.com:3478,stun:stun.uls.co.za:3478,stun:stun.voipgate.com:3478,stun:stun.voys.nl:3478 utls-imitate=hellorandomizedalpn";
    // let bridge_1: BridgeConfigBuilder = BRIDGE1_LINE.parse()?;

    // let t = builder.bridges();//.bridges().push(bridge_1);

    // let cfg: TorClientConfigBuilder = TorClientConfigBuilder::default();

    // let cfg: toml::Value = toml::from_str(
    //     r#"
    //     [[bridges.transports]]
    //     proxy_addr = "127.0.0.1:31337"
    //     "#,
    // )
    // .unwrap();
    // let cfg: TorClientConfigBuilder = cfg.try_into().unwrap();
    // let cfg = cfg.build().unwrap();


    //  let mut builder = TorClientConfig::builder();

    eprintln!("connecting to Tor...");

    // We now let the Arti client start and bootstrap a connection to the network.
    // (This takes a while to gather the necessary consensus state, etc.)
    // let tor_client = TorClient::create_bootstrapped(cfg).await?;

    Ok(())
}
