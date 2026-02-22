use tracing::info;
use tracing_subscriber::{EnvFilter, fmt};

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("typr=info"));

    fmt()
        .with_env_filter(filter)
        .with_target(true)
        .with_level(true)
        .compact()
        .init();
}

fn main() {
    init_tracing();
    info!("starting typr repl");

    if let Err(err) = typr::repl::run_repl() {
        eprintln!("fatal: {err}");
        std::process::exit(1);
    }
}
