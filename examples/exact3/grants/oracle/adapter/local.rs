use crate::ffi::*;
pub const LOCAL_NETWORK: &str = "local-network";
pub const DEVELOPMENT: &str = "development";
pub fn is_local_network(s: &str, dev: bool) -> bool {
    gr_is_local_network(s.as_bytes(), dev).unwrap()
}
pub fn is_cloud_metadata(s: &str) -> bool {
    gr_is_cloud_metadata(s.as_bytes()).unwrap()
}
pub fn is_service_type(s: &str) -> bool {
    gr_is_service_type(s.as_bytes()).unwrap()
}
