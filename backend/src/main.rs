use serde_json::Value;
use signalr_client::{CallbackHandler, ReconnectionConfig, SignalRClient};
use tracing::*;
use tracing_subscriber::{self, filter, prelude::*};

#[tokio::main]
async fn main() {
    set_tracing_subscriber();
    println!("Hello, world!");

    let mut client = SignalRClient::connect_with("livetiming.formula1.com", "signalrcore", |c| {
        c.secure();
        // c.with_port(443);
        c.with_reconnection_policy(ReconnectionConfig::default());
    })
    .await
    .unwrap();

    let feed_callback = client.register("feed".to_string(), |ctx| {
        let feed_type = ctx.argument::<String>(0).unwrap_or_default();
        let data = ctx.argument::<Value>(1).unwrap_or(Value::Null);
        let timestamp = ctx.argument::<String>(2).unwrap_or_default();

        // println!("hi");
    });

    let subscribe_result = client
        .invoke_with_args::<Value, _>("Subscribe".to_string(), |ctx| {
            ctx.argument(vec![
                "Heartbeat".to_string(),
                "ExtrapolatedClock".to_string(),
                "WeatherData".to_string(),
                "SessionInfo".to_string(),
                "SessionData".to_string(),
                "TimingData".to_string(),
            ]);
        })
        .await
        .unwrap();

    info!("subbed");

    tokio::signal::ctrl_c().await.unwrap();

    feed_callback.unregister();
    client.disconnect();
    info!("Disconnected cleanly.");
}

fn set_tracing_subscriber() {
    let targets_filter = filter::Targets::new()
        .with_target("signalr", Level::TRACE)
        .with_default(Level::DEBUG);

    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_line_number(false)
        .with_file(false)
        .without_time()
        .compact();

    tracing_subscriber::registry()
        .with(fmt_layer)
        .with(targets_filter)
        .init();
}
