use std::io::{self, BufReader};

use tracing::info;
use tracing_subscriber::{EnvFilter, fmt};

fn init_tracing(batch: bool) {
    let default = if batch { "off" } else { "typr=info" };
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default));

    fmt()
        .with_env_filter(filter)
        .with_writer(io::stderr)
        .with_target(true)
        .with_level(true)
        .compact()
        .init();
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match args.as_slice() {
        [] => {
            init_tracing(false);
            info!("starting typr repl");
            typr::repl::run_repl()
        }
        [flag] if flag == "--help" => {
            println!("Usage: typr [--script FILE|- | --help | --version]");
            println!("Without arguments, start the interactive REPL.");
            println!("Use --script - to read commands from stdin.");
            Ok(())
        }
        [flag] if flag == "--version" => {
            println!("typr {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        [flag, source] if flag == "--script" => {
            init_tracing(true);
            if source == "-" {
                typr::repl::run_script(io::stdin().lock(), "<stdin>")
            } else {
                let path = std::path::Path::new(source);
                let label = path.display().to_string();
                let file = std::fs::File::open(path)
                    .map_err(|err| format!("{label}: cannot open script: {err}"))?;
                typr::repl::run_script(BufReader::new(file), &label)
            }
        }
        _ => Err("usage: typr [--script FILE|- | --help | --version]".to_string()),
    }
}

fn main() {
    if let Err(err) = run() {
        eprintln!("fatal: {err}");
        std::process::exit(1);
    }
}
