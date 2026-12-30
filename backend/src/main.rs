use std::sync::Arc;

use anyhow::{Context, Result};
use hw_backend::{api, config::Config, envfile, settings};

const USAGE: &str = "usage: hw-backend [serve|init-config|print-env-template|--version]";

fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        None | Some("serve") => {}
        Some("print-env-template") => {
            print!("{}", settings::env_template());
            return Ok(());
        }
        // The settings file for this user, created from the template if
        // absent. A later run only names the file.
        Some("init-config") => {
            let (path, written) = envfile::init().context("writing the settings file")?;
            let what = if written {
                "wrote"
            } else {
                "kept the existing"
            };
            println!("{what} {}", path.display());
            return Ok(());
        }
        Some("--version") => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Some(other) => {
            eprintln!("unknown command {other}\n{USAGE}");
            std::process::exit(2);
        }
    }

    // Before any thread exists: loading changes the process environment.
    // A first start writes the template, so there is a file to edit.
    let _ = envfile::init();
    let env_file = envfile::load().context("reading the settings file")?;

    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| "info,tower_http=info".into());
    tracing_subscriber::fmt().with_env_filter(filter).init();

    tokio::runtime::Runtime::new()?.block_on(serve(env_file))
}

async fn serve(env_file: Option<std::path::PathBuf>) -> Result<()> {
    let cfg = Arc::new(Config::from_env()?);
    let listener = tokio::net::TcpListener::bind(cfg.listen)
        .await
        .with_context(|| format!("binding {}", cfg.listen))?;
    tracing::info!(
        listen = %cfg.listen,
        static_dir = ?cfg.static_dir,
        env_file = ?env_file,
        "hw-backend up"
    );
    axum::serve(listener, api::router(cfg))
        .await
        .context("serving")
}
