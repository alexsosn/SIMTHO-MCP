use rmcp::{ServiceExt, transport::stdio};
use simtho_mcp::{server::Simtho, transport::SimthoClient};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let enabled = std::env::var("SIMTHO_ENABLE_LIVE").as_deref() == Ok("1");
    let reviewed = std::env::var("SIMTHO_ACCESS_POLICY_REVIEWED").as_deref() == Ok("1");
    let client = if enabled && reviewed {
        Some(
            SimthoClient::for_simtho()
                .map_err(|_| anyhow::anyhow!("Could not configure SIMTHO HTTP client"))?,
        )
    } else {
        None
    };
    let service = Simtho::new(client).serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
