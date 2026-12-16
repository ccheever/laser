        let style = exact_core::style_ir::StyleIr::compile(&rules)
            .map_err(|e| format!("style: {e:?}"))?;
        kinds.push(kind as u32);
        let start = pool.len();
        pool.extend_from_slice(text.map_or("", |id| p.str(id)).as_bytes());
        let mark = encoded.len();
        encoded.extend(style.encode().map_err(|e| format!("core descriptor: {e:?}"))?);
        let index = |n: usize| u32::try_from(n).map_err(|_| "core descriptor: OutOfBounds".to_owned());
        descriptors.extend([parent.unwrap_or(u32::MAX), index(start)?, index(pool.len())?,
                            index(mark)?, index(encoded.len())?]);
    }
    let n = kinds.len();
    let mut spans = vec![0; n];
    let mut buckets = vec![0; n*2];
    let mut sizes = vec![0; n];
    let mut refs = vec![0; n];
    let capacity = (20 + pool.len() + n * 16).min(u32::MAX as usize);
    let mut scratch = vec![0; capacity];
    let mut out = vec![0; (capacity + 4 + n * 92 + encoded.len()).min(u32::MAX as usize)];
    let answer = crate::styles::ffi::cp_styles_scene(&kinds, &descriptors, &pool, &encoded,
        space.width, space.height, &mut spans, &mut buckets, &mut sizes, &mut refs,
        &mut scratch, &mut out).unwrap();
    match answer as u32 {
        0 => {
            out.truncate((answer >> 32) as usize);
            Ok(out)
        }
        10 => Err("core descriptor: OutOfBounds".into()),
        11 => Err("core descriptor: AllocationRefused".into()),
        13 => Err("core descriptor: InvalidPlan".into()),
        code => panic!("unrecognized descriptor status {code}"),
    }
