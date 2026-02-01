// https://github.com/zydou/arti/blob/main/crates/arti-client/examples/readme-with-report.rs

// apt install libsqlite3-dev

use anyhow::Result;
use arti_client::TorClient;
use arti_client::config::TorClientConfig;
use arti_client::config::TorClientConfigBuilder;

#[tokio::main]
async fn main() -> Result<()> {
    // RUST_LOG=debug
    tracing_subscriber::fmt::init();

    // The client config includes things like where to store persistent Tor network state.
    // The defaults provided are the same as the Arti standalone application, and save data
    // to a conventional place depending on operating system (for example, ~/.local/share/arti
    // on Linux platforms)
    let cfg = TorClientConfig::default();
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
    let tor_client = TorClient::create_bootstrapped(cfg).await?;

    Ok(())
}
