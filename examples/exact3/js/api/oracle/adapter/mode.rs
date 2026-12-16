fn policy(x: u32) -> GlobalAccess {
    [
        Allowed,
        MarkedTaintsBuild,
        OptInManifest,
        GrantChecked,
        Forbidden,
    ]
    .get(x as usize)
    .copied()
    .unwrap_or(Forbidden)
}
impl GlobalRule {
    pub fn access(self, mode: ExecutionMode, actor_context: bool) -> GlobalAccess {
        let bytes = [
            self.stateless,
            self.actor,
            self.build_bake,
            self.driven_verify_stateless,
            self.driven_verify_actor,
        ];
        let value = bytes
            .iter()
            .enumerate()
            .fold(0u64, |acc, (i, b)| acc | ((*b as u64) << (8 * i)));
        policy(crate::k::ja_access(value, mode as u32, actor_context).unwrap_or(4))
    }
}
pub fn global_access(name: &str, mode: ExecutionMode, actor_context: bool) -> GlobalAccess {
    policy(crate::k::ja_global_access(name.as_bytes(), mode as u32, actor_context).unwrap_or(4))
}
