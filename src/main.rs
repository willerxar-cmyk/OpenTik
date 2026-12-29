//! Binário do OpenTik: servidor local + painel web embutido (e estúdio nativo opcional).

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
    "OpenTik — motor de interação entre lives e jogos

USO:
    opentik [--host 127.0.0.1] [--port 21213] [--data-dir ./opentik-data] [--headless] [--studio]

OPÇÕES:
    --host <addr>       Endereço de escuta (padrão: 127.0.0.1; use 0.0.0.0 só em rede confiável)
    --port <porta>      Porta da API/painel (padrão: 21213; 0 escolhe uma porta livre)
    --data-dir <pasta>  Pasta de configurações, regras, playlist e uploads (padrão: ./opentik-data)
    --headless          Não abre janela nativa (o painel web continua disponível)
    --studio            Abre o estúdio nativo em Rust (requer build com --features desktop)
    --version           Mostra a versão
    -h, --help          Mostra esta ajuda

SEM --studio: inicia o servidor e o painel web em http://127.0.0.1:21213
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
            "--host" => args.host = it.next().ok_or("--host exige um valor")?,
            "--port" => {
                let value = it.next().ok_or("--port exige um valor")?;
                args.port = value
                    .parse::<u16>()
                    .map_err(|_| format!("Porta inválida: '{value}'"))?;
            }
            "--data-dir" => {
                let value = it.next().ok_or("--data-dir exige um valor")?;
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
                    "Argumento desconhecido: '{other}'. Use --help para ver as opções."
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
            eprintln!("Erro: {err}");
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
                        eprintln!("Falha ao criar runtime Tokio: {err}");
                        return;
                    }
                };
                rt.block_on(async move {
                    if let Err(err) = api::serve(server_state, &host, port).await {
                        eprintln!("Erro no servidor: {err}");
                    }
                });
            })
            .expect("falha ao iniciar thread do servidor");

        if let Err(err) = opentik::studio::run(state) {
            eprintln!("Falha ao abrir o estúdio nativo: {err}");
            std::process::exit(1);
        }
        return;
    }

    #[cfg(not(feature = "desktop"))]
    if args.studio {
        eprintln!(
            "Este binário foi compilado sem o estúdio nativo.\nRecompile com: cargo run --release --features desktop -- --studio"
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
            eprintln!("Falha ao criar runtime Tokio: {err}");
            std::process::exit(1);
        }
    };
    if let Err(err) = rt.block_on(api::serve(state, &args.host, args.port)) {
        eprintln!("Erro: {err}");
        std::process::exit(1);
    }
}
