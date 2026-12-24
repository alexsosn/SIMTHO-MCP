use rmcp::{ServiceExt, transport::stdio};
use simtho_mcp::{server::Simtho, transport::SimthoClient};

const HELP: &str = "\
SIMTHO-MCP — local read-only Syriac corpus and lexical server

Usage: simtho-mcp [--live | --offline | --help | --version]

  --live      Enable bounded live SIMTHO and SEDRA queries (six starts/minute total).
  --offline   Disable upstream access even if legacy environment flags are set.
  --help      Print this help and exit.
  --version   Print version and exit.

With no arguments, live access is disabled unless both legacy environment
flags SIMTHO_ENABLE_LIVE and SIMTHO_ACCESS_POLICY_REVIEWED equal 1.
Server mode uses MCP stdio; no upstream requests occur at startup.
Use one live process at a time; do not harvest upstream data.
";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let enabled = match args.as_slice() {
        [] => {
            std::env::var("SIMTHO_ENABLE_LIVE").as_deref() == Ok("1")
                && std::env::var("SIMTHO_ACCESS_POLICY_REVIEWED").as_deref() == Ok("1")
        }
        [arg] if arg == "--live" => true,
        [arg] if arg == "--offline" => false,
        [arg] if arg == "--help" || arg == "-h" => {
            print!("{HELP}");
            return Ok(());
        }
        [arg] if arg == "--version" || arg == "-V" => {
            println!("simtho-mcp {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        _ => anyhow::bail!("Invalid arguments. Run simtho-mcp --help."),
    };
    let client = if enabled {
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
