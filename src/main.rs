use rmcp::{ServiceExt, transport::stdio};
use simtho_mcp::{server::Simtho, transport::SimthoClient};
use std::path::PathBuf;

const HELP: &str = "\
SIMTHO-MCP — local read-only Syriac corpus and lexical server

Usage: simtho-mcp [--live | --offline] [--sedra-data FOLDER]
       simtho-mcp --help | --version

  --live      Enable bounded live SIMTHO and SEDRA queries (six starts/minute total).
  --offline   Disable upstream access even if legacy environment flags are set.
  --sedra-data FOLDER
              Answer sedra_local_* and sedra_match_cal_entry from an unpacked
              SEDRA release.
              Checked against its manifest at the first lookup; no network.
  --help      Print this help and exit.
  --version   Print version and exit.

With no arguments, live access is disabled unless both legacy environment
flags SIMTHO_ENABLE_LIVE and SIMTHO_ACCESS_POLICY_REVIEWED equal 1.
Server mode uses MCP stdio; no upstream requests occur at startup.
Use one live process at a time; do not harvest upstream data.
";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut enabled = None;
    let mut sedra_data = None;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        let joined = arg
            .to_str()
            .and_then(|arg| arg.strip_prefix("--sedra-data="));
        if (arg == "--live" || arg == "--offline") && enabled.is_none() {
            enabled = Some(arg == "--live");
        } else if (arg == "--sedra-data" || joined.is_some()) && sedra_data.is_none() {
            let folder = joined
                .map(PathBuf::from)
                .or_else(|| args.next().map(PathBuf::from));
            let folder = folder.filter(|path| path.is_dir());
            sedra_data = Some(
                folder.ok_or_else(|| anyhow::anyhow!("--sedra-data needs an existing folder."))?,
            );
        } else if arg == "--help" || arg == "-h" {
            print!("{HELP}");
            return Ok(());
        } else if arg == "--version" || arg == "-V" {
            println!("simtho-mcp {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        } else {
            anyhow::bail!("Invalid arguments. Run simtho-mcp --help.");
        }
    }
    let enabled = enabled.unwrap_or_else(|| {
        std::env::var("SIMTHO_ENABLE_LIVE").as_deref() == Ok("1")
            && std::env::var("SIMTHO_ACCESS_POLICY_REVIEWED").as_deref() == Ok("1")
    });
    let client = if enabled {
        Some(
            SimthoClient::for_simtho()
                .map_err(|_| anyhow::anyhow!("Could not configure SIMTHO HTTP client"))?,
        )
    } else {
        None
    };
    let service = Simtho::new(client)
        .with_local_sedra(sedra_data)
        .serve(stdio())
        .await?;
    service.waiting().await?;
    Ok(())
}
