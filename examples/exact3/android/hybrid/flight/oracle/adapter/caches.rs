impl Session {
    fn invalidate_encoder_caches(&mut self) {
        let features = (cfg!(all(feature = "tier2-text", exact_tier2_text)) as u32)
            | (cfg!(all(exact_native, exact_video)) as u32) << 1
            | (cfg!(exact_vectors) as u32) << 2
            | (cfg!(all(exact_native, exact_transforms)) as u32) << 3
            | (cfg!(all(exact_native, exact_dialogs)) as u32) << 4
            | (cfg!(all(exact_native, exact_scene_admission)) as u32) << 5
            | (cfg!(exact_dynamic_colours) as u32) << 6
            | (cfg!(all(exact_native, exact_native_views)) as u32) << 7;
        let mut requests = [0; 17];
        let n = k::ah_flight_invalidate_encoder_caches(features, &mut requests).unwrap();
        assert_ne!(n, 0);
        for request in &requests[..n as usize] {
            match request {
                1 => self.sent_nodes.clear(),
                2 => self.sent_children.clear(),
                3 => self.sent_inert.clear(),
                4 => self.sent_entry_nodes.clear(),
                5 => self.cover_roots.clear(),
                6 => self.prev_quiet.clear(),
                7 => self.gesture_nodes.clear(),
                8 => self.prev_gesture_styles.clear(),
                #[cfg(all(feature = "tier2-text", exact_tier2_text))]
                9 => self.tier2_delta = Default::default(),
                #[cfg(all(exact_native, exact_video))]
                10 => self.live_videos.clear(),
                #[cfg(exact_vectors)]
                11 => self.live_vectors.clear(),
                #[cfg(all(exact_native, exact_transforms))]
                12 => self.live_transforms.clear(),
                #[cfg(all(exact_native, exact_dialogs))]
                13 => self.dialogs.clear_cache(),
                #[cfg(all(exact_native, exact_scene_admission))]
                14 => self.sent_scopes.clear(),
                #[cfg(exact_dynamic_colours)]
                15 => self.dynamic_colours.clear_accent_text(),
                #[cfg(all(exact_native, exact_native_views))]
                16 => self.live_native_views.clear(),
                #[cfg(all(exact_native, exact_native_views))]
                17 => self.live_native_view_flags.clear(),
                _ => unreachable!(),
            }
        }
    }

    #[cfg(any(exact_back_fence, not(target_os = "android")))]
    fn publish_visits(&mut self, visits: &[u64]) {
        self.snapshot_back_popped.resize(visits.len(), 0);
        let mut out = self.snapshot_back_popped.as_mut_slice();
        let mut input = visits;
        loop {
            let n = input.len().min(u32::MAX as usize);
            let (visits, rest) = input.split_at(n);
            let (dst, tail) = out.split_at_mut(n);
            let mut count = [0];
            let need = k::ah_popped_publish(&mut count, dst, visits).unwrap();
            assert_eq!(need, 0);
            assert_eq!(count[0] as usize, n);
            if rest.is_empty() {
                break;
            }
            input = rest;
            out = tail;
        }
    }
}
