#[allow(unsafe_code, unused_imports, dead_code)]
mod notify {
    #[link(name="notices",kind="static")]
    extern "C" {}
    include!(env!("NOTIFICATIONS_ABI"));
}

pub(crate) struct PendingBreaks(notify::host::Session);
impl Default for PendingBreaks {
    fn default() -> Self {
        let mut session = notify::host::Session::new(1).unwrap();
        session.create(0).unwrap();
        Self(session)
    }
}
impl PendingBreaks {
    pub fn push(&mut self, breaks: &mut Vec<Entity>, entity: Entity) {
        let ordinal = self.0.update(0, breaks.is_empty(), entity.index, entity.generation).unwrap();
        let slot = ordinal.checked_sub(1).expect("pending break reservation") as usize;
        if slot == breaks.len() {
            breaks.push(entity);
        } else {
            breaks[slot] = entity;
        }
    }
}
