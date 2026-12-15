pub fn decode_transform_tail(s: &[u8]) -> Option<TransformTail> {
    let mut dst = vec![0; 3 + s.len() / 2];
    let n = crate::ah_k::ah_transforms_decode_transform_tail(s, &mut dst).unwrap();
    if n == 0 {
        return None;
    }
    let mut it = dst[..n as usize].iter().copied();
    let whole = it.next()? != 0;
    let nr = it.next()?;
    let count = it.next()?;
    let removals = it.by_ref().take(nr as usize).collect();
    let mut upserts = Vec::new();
    for _ in 0..count {
        let node = it.next()?;
        let mut values = [0.; 6];
        for v in &mut values {
            *v = f32::from_bits(it.next()?);
        }
        upserts.push((node, values));
    }
    Some(TransformTail {
        whole,
        removals,
        upserts,
    })
}
#[cfg(all(exact_native, exact_hrefs))]
impl crate::Session {
    pub fn press_or_external_href(
        &mut self,
        revision: u64,
        node: u32,
        generation: u32,
        now_ms: u64,
    ) -> Option<String> {
        use crate::ah_k::ah_transforms_press_or_external_href as step;
        use exact_core_engine::ExternalHrefOutcome;
        let mut action = step(self.sync_auth_fence_at(now_ms), false, false, 0).unwrap();
        if action == 1 {
            action = step(
                false,
                self.engine.seen_auth_epoch() != self.snapshot_auth_epoch,
                false,
                0,
            )
            .unwrap();
        }
        #[cfg(exact_dialogs)]
        if action == 1 {
            action = step(
                false,
                false,
                self.dialogs.blocks_background_node(&self.snapshot, node),
                0,
            )
            .unwrap();
        }
        if action != 1 {
            return None;
        }
        let target = exact_scene::Target::new(revision, node, generation);
        let (code, dest) = match self.engine.live_external_href(target) {
            ExternalHrefOutcome::External(s) => (1, Some(s)),
            ExternalHrefOutcome::Blocked => (2, None),
            ExternalHrefOutcome::NotExternal => (3, None),
        };
        match step(false, false, false, code).unwrap() {
            2 => dest,
            3 => {
                let _ = self.press(revision, node, generation, now_ms);
                None
            }
            _ => None,
        }
    }
}
