//! Checked route declarations, locations, query reads and encoded path pieces.
use super::*;
#[path = "routes_guards.rs"]
mod guards;
pub(super) use guards::check_route_guards;
#[path = "routes_pages.rs"]
mod pages;
pub use pages::is_external_pages_call;
pub(super) use pages::pages_source;
include!("route_table.rs");
include!("route_calls.rs");
include!("route_location.rs");
include!("route_path.rs");
include!("route_queries.rs");
include!("route_decl.rs");
