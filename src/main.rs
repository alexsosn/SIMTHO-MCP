use rmcp::{
    ServiceExt,
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock},
    tool, tool_router,
    transport::stdio,
};
use simtho_mcp::query::{QueryInput, preview};

#[derive(Clone)]
struct Simtho;

#[tool_router(server_handler)]
impl Simtho {
    #[tool(description = "Report SIMTHO-MCP availability; no live corpus access is implemented.")]
    fn simtho_status(&self) -> String {
        "Offline bootstrap. Provider: https://simtho.bethmardutho.org/. No live retrieval, verified corpus ID or schema.".into()
    }

    #[tool(
        description = "Preview candidate CQL only. Does not execute a corpus query or verify a hit."
    )]
    fn simtho_preview_query(&self, Parameters(input): Parameters<QueryInput>) -> CallToolResult {
        match preview(&input) {
            Ok(cql) => CallToolResult::success(vec![ContentBlock::text(format!(
                "UNEXECUTED candidate CQL (schema unverified): {cql}"
            ))]),
            Err(message) => CallToolResult::error(vec![ContentBlock::text(message)]),
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let service = Simtho.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
