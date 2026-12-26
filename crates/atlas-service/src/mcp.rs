//! Real rmcp streamable HTTP; no transport session is treated as identity.
use crate::rest::get_node;
use atlas_application::{Atlas, planning_sidecar};
use atlas_domain::{AtlasError, ComposeRequest, MAX_BYTES, NodeKind, Principal, Query, Report};
use rmcp::{
    ErrorData, RoleServer, ServerHandler,
    model::{
        CallToolRequestParams, CallToolResponse, CallToolResult, ListResourcesResult,
        ListToolsResult, PaginatedRequestParams, ReadResourceRequestParams, ReadResourceResponse,
        ReadResourceResult, Resource, ResourceContents, ServerCapabilities, ServerConfig, Tool,
    },
    service::RequestContext,
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
    },
};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

#[derive(Clone)]
pub struct AtlasMcp {
    atlas: Atlas,
}
fn caller(ctx: &RequestContext<RoleServer>) -> std::result::Result<Principal, ErrorData> {
    ctx.extensions
        .get::<axum::http::request::Parts>()
        .and_then(|parts| parts.extensions.get::<Principal>())
        .cloned()
        .ok_or_else(|| ErrorData::invalid_params("authenticated caller required", None))
}
fn parse<T: DeserializeOwned>(v: Value) -> atlas_domain::Result<T> {
    serde_json::from_value(v).map_err(|_| AtlasError::Invalid("tool arguments"))
}
fn tool_error(e: AtlasError) -> CallToolResult {
    let error = match e {
        AtlasError::Unauthenticated => "UNAUTHENTICATED",
        AtlasError::Forbidden => "FORBIDDEN",
        AtlasError::NotFound => "NOT_FOUND",
        AtlasError::Conflict => "CONFLICT",
        AtlasError::Limit => "LIMIT_EXCEEDED",
        AtlasError::Unsupported(_) => "UNSUPPORTED",
        AtlasError::Invalid(_) => "INVALID_INPUT",
        AtlasError::Unavailable | AtlasError::Integrity => "CATALOG_UNAVAILABLE",
    };
    CallToolResult::structured_error(json!({"error":error}))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NodeRequest {
    snapshot: u64,
    id: String,
}
fn query_schema(compose: bool) -> Value {
    let mut schema = json!({"type":"object","additionalProperties":false,"required":["snapshot"],"properties":{
        "snapshot":{"type":"integer","minimum":0},
        "required_capability_ids":{"type":"array","items":{"type":"string"},"maxItems":50},
        "text":{"type":["string","null"],"maxLength":256},
        "constraints":{"type":"object","additionalProperties":{"type":"string"}},
        "limits":{"type":"object","additionalProperties":false,"required":["depth","nodes","edges","options"],"properties":{"depth":{"type":"integer","minimum":1,"maximum":8},"nodes":{"type":"integer","minimum":1,"maximum":500},"edges":{"type":"integer","minimum":1,"maximum":2000},"options":{"type":"integer","minimum":1,"maximum":50}}},
        "environment":{"type":["string","null"]},"fixture":{"type":["string","null"]}
    }});
    if compose {
        schema["required"] = json!(["snapshot", "intent_digest", "approved_requirement_refs"]);
        schema["properties"]["intent_digest"] = json!({"type":"string","pattern":"^[a-f0-9]{64}$"});
        schema["properties"]["approved_requirement_refs"] =
            json!({"type":"array","items":{"type":"string"},"maxItems":50});
    }
    schema
}
fn tool(name: &'static str, desc: &'static str, schema: Value) -> Tool {
    Tool::new(name, desc, schema.as_object().cloned().unwrap_or_default())
}

impl ServerHandler for AtlasMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .build(),
        )
    }
    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        ctx: RequestContext<RoleServer>,
    ) -> std::result::Result<ListToolsResult, ErrorData> {
        caller(&ctx)?;
        Ok(ListToolsResult::with_all_items(vec![
            tool(
                "find_capabilities",
                "Discover scoped candidate components at an explicit immutable snapshot",
                query_schema(false),
            ),
            tool(
                "get_component",
                "Read one exact scoped component revision",
                json!({"type":"object","additionalProperties":false,"required":["snapshot","id"],"properties":{"snapshot":{"type":"integer","minimum":0},"id":{"type":"string"}}}),
            ),
            tool(
                "resolve_dependencies",
                "Resolve bounded dependency paths and return evidence-only planning candidate",
                query_schema(true),
            ),
            tool(
                "validate_composition",
                "Recompute and validate the exact report against current and historic snapshot",
                json!({"type":"object","additionalProperties":false,"required":["report"],"properties":{"report":{"type":"object"}}}),
            ),
        ]))
    }
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        ctx: RequestContext<RoleServer>,
    ) -> std::result::Result<CallToolResponse, ErrorData> {
        let p = caller(&ctx)?;
        let args = Value::Object(request.arguments.unwrap_or_default());
        let result: atlas_domain::Result<Value> =
            tokio::time::timeout(std::time::Duration::from_secs(5), async {
                match request.name.as_ref() {
                    "find_capabilities" => {
                        let q: Query = parse(args)?;
                        Ok(json!({"items":self.atlas.discover(&p,q).await?}))
                    }
                    "get_component" => {
                        let q: NodeRequest = parse(args)?;
                        let node = get_node(&self.atlas, &p, q.snapshot, &q.id, None).await?;
                        if !matches!(
                            node.kind,
                            NodeKind::Component | NodeKind::Release | NodeKind::Skill
                        ) {
                            return Err(AtlasError::NotFound);
                        }
                        Ok(json!(node))
                    }
                    "resolve_dependencies" => {
                        let q: ComposeRequest = parse(args)?;
                        let r = self.atlas.resolve(&p, q).await?;
                        Ok(json!({"report":r,"planningCandidate":planning_sidecar(&r)}))
                    }
                    "validate_composition" => {
                        #[derive(Deserialize)]
                        #[serde(deny_unknown_fields)]
                        struct Validate {
                            report: Report,
                        }
                        let q: Validate = parse(args)?;
                        Ok(json!(self.atlas.validate(&p, q.report).await?))
                    }
                    _ => Err(AtlasError::Unsupported("unknown tool")),
                }
            })
            .await
            .unwrap_or(Err(AtlasError::Unavailable));
        Ok(match result {
            Ok(v) => CallToolResult::structured(v),
            Err(e) => tool_error(e),
        }
        .into())
    }
    async fn list_resources(
        &self,
        _: Option<PaginatedRequestParams>,
        ctx: RequestContext<RoleServer>,
    ) -> std::result::Result<ListResourcesResult, ErrorData> {
        let p = caller(&ctx)?;
        let s = self
            .atlas
            .current(&p)
            .await
            .map_err(|_| ErrorData::internal_error("catalog unavailable", None))?;
        let resources = s
            .graph
            .nodes
            .values()
            .filter_map(|n| {
                let kind = match n.kind {
                    NodeKind::Component | NodeKind::Release | NodeKind::Skill => "components",
                    NodeKind::Contract => "contracts",
                    _ => return None,
                };
                Some(
                    Resource::new(
                        format!("atlas://catalog/{}/{}/{}", s.revision, kind, n.id),
                        n.name.clone(),
                    )
                    .with_mime_type("application/json"),
                )
            })
            .collect();
        Ok(ListResourcesResult::with_all_items(resources))
    }
    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        ctx: RequestContext<RoleServer>,
    ) -> std::result::Result<ReadResourceResponse, ErrorData> {
        let p = caller(&ctx)?;
        let bad = || ErrorData::invalid_params("resource not found or inaccessible", None);
        let suffix = request
            .uri
            .strip_prefix("atlas://catalog/")
            .ok_or_else(bad)?;
        let mut parts = suffix.splitn(3, '/');
        let revision = parts
            .next()
            .and_then(|s| s.parse::<u64>().ok())
            .ok_or_else(bad)?;
        let kind = parts.next().ok_or_else(bad)?;
        let id = parts.next().ok_or_else(bad)?;
        let expected = match kind {
            "components" => None,
            "contracts" => Some(NodeKind::Contract),
            _ => return Err(bad()),
        };
        let node = get_node(&self.atlas, &p, revision, id, expected)
            .await
            .map_err(|e| match e {
                AtlasError::Unavailable | AtlasError::Integrity => {
                    ErrorData::internal_error("catalog unavailable", None)
                }
                _ => bad(),
            })?;
        if kind == "components"
            && !matches!(
                node.kind,
                NodeKind::Release | NodeKind::Component | NodeKind::Skill
            )
        {
            return Err(bad());
        }
        let encoded = serde_json::to_string(&node)
            .map_err(|_| ErrorData::internal_error("catalog unavailable", None))?;
        Ok(ReadResourceResult::new(vec![
            ResourceContents::text(encoded, request.uri).with_mime_type("application/json"),
        ])
        .into())
    }
}

pub fn service(atlas: Atlas) -> StreamableHttpService<AtlasMcp, LocalSessionManager> {
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_max_request_body_bytes(MAX_BYTES);
    StreamableHttpService::new(
        move || {
            Ok(AtlasMcp {
                atlas: atlas.clone(),
            })
        },
        Default::default(),
        config,
    )
}
