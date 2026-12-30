//! `just probe [host:port]`: GET /api/health from a running backend and print
//! the answer - "is it the backend or the browser". No argument: the address
//! the backend itself would listen on (HW_APP_LISTEN, else its default).

use std::time::Duration;

use anyhow::{Context, Result};
use hw_backend::{envfile, settings};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> Result<()> {
    let _ = envfile::load();
    let addr = match std::env::args().nth(1) {
        Some(a) if !a.is_empty() => a,
        _ => settings::var("HW_APP_LISTEN").expect("has a default"),
    };
    let ask = async {
        let mut s = tokio::net::TcpStream::connect(&addr).await?;
        s.write_all(format!("GET /api/health HTTP/1.0\r\nHost: {addr}\r\n\r\n").as_bytes())
            .await?;
        let mut out = String::new();
        s.read_to_string(&mut out).await?;
        std::io::Result::Ok(out)
    };
    let out = tokio::time::timeout(Duration::from_secs(5), ask)
        .await
        .with_context(|| format!("{addr}: no answer within 5 s"))?
        .with_context(|| format!("{addr}: backend not reachable"))?;
    println!("{out}");
    Ok(())
}
