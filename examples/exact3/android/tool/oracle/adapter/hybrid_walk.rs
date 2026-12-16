    // Stage 2: K walks the staged APK's central directory (at_hybrid_walk)
    // and decides every refusal up to the DEX numbering. The host runs only
    // the checks other crates own, when K asks: the IBC verifier, the
    // font-stacks JSON parser and the resource receipt.
    let (payload, table, count) = match directory_in_range(bytes, 4, HYBRID_MAX_ENTRIES) {
        Some((end, start, count)) => (&bytes[..start], &bytes[start..end], count as u32),
        None => (&bytes[..0], &bytes[..0], u32::MAX),
    };
    let world = expected.world.as_deref();
    let mut state = [0u64; 32];
    let mut names = vec![0u32; 2 * count.min(512) as usize];
    let mut rows = vec![0u32; 8 * count.min(512) as usize];
    let mut text = vec![0u8; 65792 + 6 * world.map_or(0, str::len)];
    let said = |text: &[u8], state: &[u64]| String::from_utf8_lossy(&text[..state[17] as usize]).into_owned();
    let mut resource_inventory = None;
    let mut modules = None;
    loop {
        let status = crate::ffi::at_hybrid_walk(
            payload,
            table,
            count,
            bytes.len() as u64,
            world.unwrap_or("").as_bytes(),
            world.is_some(),
            expected.allow_cleartext,
            &mut state,
            &mut names,
            &mut rows,
            &mut text,
        )
        .unwrap();
        match status {
            0 => break,
            1 => return Err(said(&text, &state)),
            2 => {}
            _ => panic!("at_hybrid_walk refused the adapter's buffers"),
        }
        let row = &rows[8 * state[22] as usize..][..8];
        let data = &payload[row[4] as usize..][..row[5] as usize];
        match state[21] {
            1 => exact_js_ibex::verify_ibc_bytes(data)
                .map_err(|e| format!("{HYBRID_IBC} verification failed: {e}"))?,
            2 => {
                let parsed: serde_json::Value = serde_json::from_slice(data)
                    .map_err(|e| format!("{HYBRID_FONT_STACKS} is not valid JSON: {e}"))?;
                if !parsed.is_object() {
                    return Err(format!("{HYBRID_FONT_STACKS} must be a JSON object"));
                }
            }
            3 => {
                let mut resources = crate::native_views::resources::Receipt::default();
                for row in rows[..8 * state[16] as usize].chunks(8) {
                    let data = &payload[row[4] as usize..][..row[5] as usize];
                    match row[0] {
                        2 => modules = Some(data),
                        3 => resource_inventory = Some(data),
                        14 => resources.record(&crate::verify::Entry {
                            name: std::str::from_utf8(&table[row[2] as usize..][..row[3] as usize]).unwrap(),
                            method: row[6] as u16,
                            uncompressed_len: row[7] as usize,
                            data,
                        })?,
                        _ => {}
                    }
                }
                resources.verify(resource_inventory, modules)?;
            }
            4 => {
                let ext = if state[22] == 1 { ".shaders" } else { ".assets" };
                return Err(format!("{}{:?})", said(&text, &state), Some(format!("assets/{}{ext}", world.unwrap()))));
            }
            _ => panic!("at_hybrid_walk asked for an unknown host step"),
        }
    }
    let mut sizes = HybridSizes {
        apk: state[6],
        android_library: state[7],
        surface_library: state[8],
        dex: state[9],
        resources: state[10],
        plan: state[11],
        shaders: state[12],
        signature: state[13],
        zip_overhead: 0,
    };
    let mut dex_entries: Vec<(usize, &[u8])> = vec![(0, &bytes[..0]); state[19] as usize];
    let (mut android_lib, mut surface_lib, mut plan_bytes, mut vectors_bytes) = (None, None, None, None);
    let (mut ibc_bytes, mut launch_exls_bytes, mut world_name_bytes) = (None, None, None);
    let (mut shader_entry, mut asset_entry): (Option<(&str, &[u8])>, Option<(&str, &[u8])>) = (None, None);
    for row in rows[..8 * state[16] as usize].chunks(8) {
        let name = std::str::from_utf8(&table[row[2] as usize..][..row[3] as usize]).unwrap();
        let data = &payload[row[4] as usize..][..row[5] as usize];
        match row[0] {
            1 => plan_bytes = Some(data),
            4 => vectors_bytes = Some(data),
            5 => ibc_bytes = Some(data),
            6 => launch_exls_bytes = Some(data),
            8 => world_name_bytes = Some(data),
            9 => shader_entry = Some((name, data)),
            10 => asset_entry = Some((name, data)),
            11 => android_lib = Some(data),
            12 => surface_lib = Some(data),
            13 => dex_entries[row[1] as usize - 1] = (row[1] as usize, data),
            _ => {}
        }
    }
