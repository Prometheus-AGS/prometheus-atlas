//! Independent actual rmcp SDK protocol client. Reads one private input via stdin;
//! does not import Atlas application/domain implementation or its resolver.
use rmcp::{
    ServiceExt,
    model::{CallToolRequestParams, ClientConfig, ReadResourceRequestParams},
    transport::{
        StreamableHttpClientTransport, streamable_http_client::StreamableHttpClientTransportConfig,
    },
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{self, Read};

#[derive(Deserialize)]
struct Input {
    url: String,
    token: String,
    operation: String,
    name: String,
    #[serde(default)]
    arguments: Value,
}
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut body = String::new();
    io::stdin().read_to_string(&mut body)?;
    let i: Input = serde_json::from_str(&body)?;
    let cfg = StreamableHttpClientTransportConfig::with_uri(i.url).auth_header(i.token);
    let transport = StreamableHttpClientTransport::from_config(cfg);
    let client = ClientConfig::default().serve(transport).await?;
    let out = match i.operation.as_str() {
        "call" => {
            let args = i
                .arguments
                .as_object()
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("expected object"))?;
            let result = client
                .call_tool(CallToolRequestParams::new(i.name).with_arguments(args))
                .await?;
            json!(result)
        }
        "resource" => json!(
            client
                .read_resource(ReadResourceRequestParams::new(i.name))
                .await?
        ),
        _ => anyhow::bail!("unknown oracle operation"),
    };
    println!("{}", serde_json::to_string(&out)?);
    client.cancel().await?;
    Ok(())
}
