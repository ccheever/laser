#[path="abi/faces.rs"]
mod faces;
#[path="abi/web.rs"]
mod web;
#[path="abi/mcp.rs"]
mod mcp;
#[path="abi/projection.rs"]
mod projection;
#[path="abi/manifest_value.rs"]
mod manifest_value;
pub use faces::{cli_tool_signature,cli_face_digest,cli_type_text};
pub use web::cli_web_manifest;
pub use mcp::cli_mcp_progressive;
pub use projection::cli_project;
pub use manifest_value::{cli_to_json,cli_manifest_hash};
#[path="abi/routes.rs"]
mod routes;
#[path="abi/agent_manifest.rs"]
mod agent_manifest;
pub use routes::cli_manifest_start;
pub use agent_manifest::{cli_prepare_face,cli_append_tool,cli_manifest_finish};
