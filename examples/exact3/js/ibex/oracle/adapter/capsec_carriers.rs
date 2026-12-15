fn is_globally_routable_v4() {
    crate::k::ibx_ipv4(u32::from(v4)).unwrap()
}
fn is_globally_routable_v6() {
    let n = u128::from(v6);
    crate::k::ibx_ipv6((n >> 64) as u64, n as u64).unwrap()
}
fn is_redirect_status() {
    crate::k::ibx_redirect(status.into()).unwrap()
}
fn strip_cross_origin_credentials() {
    headers.retain(|(name, _)| !crate::k::ibx_sensitive(name.as_bytes()).unwrap());
}
