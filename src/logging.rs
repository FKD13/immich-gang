use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

/// initialize logging. default `debug` in debug mode, `info` in release
pub fn init() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        // log debug when developing
        let default_level = match cfg!(debug_assertions) {
            true => "debug",
            false => "info",
        };
        EnvFilter::new(format!(
            "{}={default_level},tower_http={default_level}",
            env!("CARGO_CRATE_NAME")
        ))
    });

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer())
        .init();
}
