pub(super) fn digest(bindings: &Bindings) -> u64 {
    let mut hash = ffi::gs_binding_start().unwrap();
    bindings.each(|player, target, controls, axis| {
        ffi::gs_binding_row(
            &mut hash,
            player.0.into(),
            target.as_bytes(),
            controls.len() as u64,
        )
        .unwrap();
        for control in controls {
            ffi::gs_binding_control(&mut hash, control.as_bytes()).unwrap();
        }
        let (zone, scale) = axis
            .map(|a| (a.dead_zone.to_bits(), a.scale.to_bits()))
            .unwrap_or_default();
        ffi::gs_binding_shape(&mut hash, axis.is_some(), zone, scale).unwrap();
    });
    ffi::gs_binding_digest(&hash).unwrap()
}
impl<V: crate::ViewStorage> Session<V> {
    #[cfg(debug_assertions)]
    pub fn binding_visits(&self) -> usize {
        let count = self.rules_ref().map(|rules| rules.hub.binding_visits());
        ffi::gs_binding_visits(count.is_some(), count.unwrap_or_default() as u64)
            .unwrap()
            .try_into()
            .unwrap()
    }
}
