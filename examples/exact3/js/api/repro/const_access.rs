mod k {
    include!(env!("K_ABI"));
}
pub const fn access(actor: bool) -> u32 {
    match k::access(actor) {
        Ok(v) => v,
        Err(_) => 4,
    }
}
const POLICY: u32 = access(true);
