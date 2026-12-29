//! OpenTik binary: local server + embedded web panel (and optional native studio).

use opentik::{api, state::AppState};
use std::path::PathBuf;

struct Args {
    host: String,
    port: u16,
    data_dir: PathBuf,
    studio: bool,
    headless: bool,
}

fn usage() -> &'static str {
    "OpenTik — real-time interaction engine between live streams and games

USAGE:
    opentik [--host 127.0.0.1] [--port 21213] [--data-dir ./opentik-data] [--headless] [--studio]

OPTIONS:
    --host <addr>       Bind address (default: 127.0.0.1; use 0.0.0.0 only on trusted networks)
    --port <port>       API/panel port (default: 21213; 0 picks a free port)
    --data-dir <dir>    Settings, rules, playlist and uploads folder (default: ./opentik-data)
    --headless          Do not open a native window (the web panel stays available)
    --studio            Open the native Rust studio (requires a build with --features desktop)
    --version           Print the version
    -h, --help          Show this help

WITHOUT --studio: starts the server and web panel at http://127.0.0.1:21213
"
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        host: "127.0.0.1".to_string(),
        port: 21213,
        data_dir: std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("opentik-data"),
        studio: false,
        headless: false,
    };

    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--host" => args.host = it.next().ok_or("--host requires a value")?,
            "--port" => {
                let value = it.next().ok_or("--port requires a value")?;
                args.port = value
                    .parse::<u16>()
                    .map_err(|_| format!("Invalid port: '{value}'"))?;
            }
            "--data-dir" => {
                let value = it.next().ok_or("--data-dir requires a value")?;
                args.data_dir = PathBuf::from(value);
            }
            "--headless" => args.headless = true,
            "--studio" | "--gui" => args.studio = true,
            "--version" | "-V" => {
                println!("{} {}", opentik::APP_NAME, opentik::VERSION);
                std::process::exit(0);
            }
            "--help" | "-h" => {
                println!("{}", usage());
                std::process::exit(0);
            }
            other => {
                return Err(format!(
                    "Unknown argument: '{other}'. Use --help to see the available options."
                ))
            }
        }
    }
    Ok(args)
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "opentik=info,info".into()),
        )
        .with_target(false)
        .compact()
        .init();

    let args = match parse_args() {
        Ok(a) => a,
        Err(err) => {
            eprintln!("Error: {err}");
            std::process::exit(2);
        }
    };

    let state = AppState::new(args.data_dir.clone(), args.host.clone(), args.port);

    #[cfg(feature = "desktop")]
    if args.studio {
        let server_state = state.clone();
        let host = args.host.clone();
        let port = args.port;
        std::thread::Builder::new()
            .name("opentik-server".to_string())
            .spawn(move || {
                let rt = match tokio::runtime::Builder::new_multi_thread()
                    .enable_all()
                    .build()
                {
                    Ok(rt) => rt,
                    Err(err) => {
                        eprintln!("Failed to create the Tokio runtime: {err}");
                        return;
                    }
                };
                rt.block_on(async move {
                    if let Err(err) = api::serve(server_state, &host, port).await {
                        eprintln!("Server error: {err}");
                    }
                });
            })
            .expect("failed to start the server thread");

        if let Err(err) = opentik::studio::run(state) {
            eprintln!("Failed to open the native studio: {err}");
            std::process::exit(1);
        }
        return;
    }

    #[cfg(not(feature = "desktop"))]
    if args.studio {
        eprintln!(
            "This binary was built without the native studio.\nRebuild with: cargo run --release --features desktop -- --studio"
        );
        std::process::exit(2);
    }

    let _ = args.headless;

    let rt = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(err) => {
            eprintln!("Failed to create the Tokio runtime: {err}");
            std::process::exit(1);
        }
    };
    if let Err(err) = rt.block_on(api::serve(state, &args.host, args.port)) {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}
