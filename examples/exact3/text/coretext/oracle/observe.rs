pub(crate) fn observed(c: char) -> u32 {
    let mut bits = 0;
    for (i, bit) in [
        is_western_typography_punct(c),
        is_coalescable_script_char(c),
        is_safe_ltr_space_edge_neighbor(c),
        is_cjk_punct_outside(c),
        is_cjk_compressible_edge(c),
        is_safe_fallback_neighbor(c, false),
        is_safe_fallback_neighbor(c, true),
    ]
    .into_iter()
    .enumerate()
    {
        bits |= (bit as u32) << i;
    }
    bits | coalesce_script_core(c).map_or(0, |s| (s as u32 + 1) << 8)
}

pub(crate) fn cache_trace() {
    use laser_ct::ffi::*;
    use word_cache::CachedWord;
    let mut cache = WordCache::default();
    let mut index = vec![];
    let mut payload = laser_ct::host::Session::new(1).unwrap();
    payload.create(0).unwrap();
    let mut trace = vec![];
    let mut operations = 0;
    for i in 0..=8212u32 {
        let (word, safe) = match i {
            0 => ("".to_string(), false),
            1 => ("a".repeat(65), false),
            2 => ("a".repeat(64), true),
            3 | 4 | 5 | 6 => ("βeta".into(), i == 5),
            _ => (format!("k{i}"), i % 3 != 0),
        };
        let f = if i < 8 { 3 } else { i % 13 };
        let key = WordCacheKey {
            font: FontId(f),
            lang: Lang(0),
            level: BidiLevel(0),
            features: FeatureSetId(0),
        };
        let raw = [f, 16f32.to_bits(), 0, 0, 0];
        let entry = CachedWord {
            glyphs: Box::default(),
            cluster_count: i as u16,
            safe_interior_clusters: Box::default(),
            concat_safe: safe,
        };
        cache.insert(key, &word, entry);
        let n = ct_cache_need(&index).unwrap() as usize;
        if n > index.len() {
            index.resize(n, 0);
        }
        let event = ct_insert(&mut index, &raw, word.as_bytes(), safe).unwrap();
        assert!(payload.ct_save_packet(0, event, &[i]).unwrap());
        let hit = ct_get(&index, &raw, word.as_bytes()).unwrap();
        let saved = cache.get(&key, &word).map(|v| v.cluster_count as u32);
        assert_eq!(ct_cache_len(&index).unwrap() as usize, cache.len());
        let mut value = [0];
        let size = payload
            .ct_read(0, u64::from(hit), 0, 0, false, 0, &mut value)
            .unwrap();
        assert_eq!(size, if saved.is_some() { 1 } else { u32::MAX });
        assert_eq!(saved, (size == 1).then_some(value[0]));
        if i < 16 {
            assert_eq!(ct_bucket(&index, &raw).unwrap(), cache.has_bucket(&key));
            trace.extend([
                word.len() as u8,
                safe as u8,
                f as u8,
                cache.len() as u8,
                saved.unwrap_or(255) as u8,
            ]);
            trace.extend(word.as_bytes());
        }
        operations += 1;
    }
    std::fs::write("cache.bin", trace).unwrap();
    println!("cache_operations {operations}");
}
pub(crate) fn observed_snap(x:f64)->f32 { snap_x_offset(x) }
