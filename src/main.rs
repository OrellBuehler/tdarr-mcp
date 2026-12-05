use rmcp::ServiceExt;
use tdarr_mcp::config::Config;
use tdarr_mcp::registry::{Ctx, CtxInner};
use tdarr_mcp::server::{build_registry, TdarrServer};
use tdarr_mcp::tdarr::client::TdarrClient;

#[tokio::main]
async fn main() {
    let config = match Config::from_env() {
        Ok(c) => c,
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(1);
        }
    };

    let ctx = Ctx::new(CtxInner {
        client: TdarrClient::new(&config.base_url, &config.api_key),
        allow_destructive: config.allow_destructive,
    });

    let server = TdarrServer::new(build_registry(ctx));
    let result = async {
        let running = server.serve(rmcp::transport::stdio()).await?;
        running.waiting().await?;
        Ok::<_, Box<dyn std::error::Error>>(())
    }
    .await;
    if let Err(e) = result {
        eprintln!("Failed to start tdarr-mcp: {e}");
        std::process::exit(1);
    }
}
