pub fn decode_transform_tail(s: &[u8]) -> Option<TransformTail> {
    let wide = s.len() > 65536;
    let dst = if wide {
        crate::ah_loan::paged(3, s, crate::ah_k::ah_media_window)?
    } else {
        let words = crate::ah_k::ah_media_reserve(1, s.len() as u32, 0).unwrap();
        let mut dst = vec![0; words as usize];
        let n = crate::ah_k::ah_transforms_decode_transform_tail(s, &mut dst).unwrap();
        if n == 0 {
            return None;
        }
        dst.truncate(n as usize);
        dst
    };
    let mut it = dst.iter().copied();
    let whole = it.next()? != 0;
    let nr = it.next()?;
    let count = it.next()?;
    let removals = it.by_ref().take(nr as usize).collect();
    let mut upserts = Vec::with_capacity(count as usize);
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
        let session = self.snapshot.header.session;
        let mut bank = [0; 6];
        let mut dest = None;
        let mut op = 0;
        let mut response = (0, 0);
        loop {
            op = step(
                &mut bank,
                session,
                revision,
                node,
                generation,
                op,
                cfg!(exact_dialogs),
                0,
                response.0,
                response.1,
            )
            .unwrap();
            response = match op {
                0 => return None,
                1 => (self.sync_auth_fence_at(now_ms) as u64, 0),
                2 => (self.engine.seen_auth_epoch(), self.snapshot_auth_epoch),
                #[cfg(exact_dialogs)]
                3 => (
                    self.dialogs.blocks_background_node(&self.snapshot, node) as u64,
                    0,
                ),
                4 => {
                    let target = exact_scene::Target::new(revision, node, generation);
                    match self.engine.live_external_href(target) {
                        ExternalHrefOutcome::External(s) => {
                            dest = Some(s);
                            (1, 0)
                        }
                        ExternalHrefOutcome::Blocked => (2, 0),
                        ExternalHrefOutcome::NotExternal => (3, 0),
                    }
                }
                5 => (self.press(revision, node, generation, now_ms) as u64, 0),
                6 => return dest,
                _ => unreachable!("invalid completion of synchronous href request"),
            };
        }
    }
}
