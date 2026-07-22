mod config;
mod dsl;
mod nethack_cmd;
mod schema;
mod server;
mod session;
mod state;
mod terminal;

use clap::Parser;
use rmcp::service::serve_server;
use rmcp::transport::stdio;
use tracing_subscriber::EnvFilter;

use crate::config::Config;
use crate::server::NethackServer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")),
        )
        .with_writer(std::io::stderr)
        .init();

    let cfg = Config::parse();
    tracing::info!(?cfg, "starting nethack-mcp");

    let server = NethackServer::new(&cfg)?;
    let (stdin, stdout) = stdio();
    let running = serve_server(server, (stdin, stdout)).await?;
    running.waiting().await?;
    Ok(())
}
