        fn words(k: &ReframeKey) -> [u64; 13] {
            let (size, safe, scale, revision, settings, _) = k;
            #[cfg(debug_assertions)]
            let proof = [settings.prove_present, settings.prove_scratch];
            #[cfg(not(debug_assertions))]
            let proof = [false; 2];
            [
                size.width.to_bits() as u64, size.height.to_bits() as u64,
                safe.x.to_bits() as u64, safe.y.to_bits() as u64,
                safe.width.to_bits() as u64, safe.height.to_bits() as u64,
                scale.to_bits() as u64, revision.0, settings.reduced_motion as u64,
                settings.increased_contrast as u64, settings.dark as u64,
                proof[0] as u64, proof[1] as u64,
            ]
        }
        let same_key = same_tick && !collapsed && rig.reframe_key().as_ref().is_some_and(|prior| {
            crate::kv::gc_views_reframe_equal(&words(prior), &words(&key), prior.5 == key.5).unwrap()
        });
