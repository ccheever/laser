    // Stage 1 is K (at_hybrid_stage1): the host reads each unstripped symbol
    // table when K asks for it.
    let mut unstripped_android_symbols: Option<String> = None;
    {
        let world = expected.world.as_deref();
        let wdebug = world.map(|w| format!("{w:?}")).unwrap_or_default();
        let mut bits = 0u32;
        if options.expect_dynamic_colours {
            bits |= 1;
        }
        if options.unstripped_android.is_some() {
            bits |= 32;
        }
        if options.unstripped_surface.is_some() {
            bits |= 64;
        }
        let mut state = [0u64; 32];
        let mut symbols = String::new();
        loop {
            // Room for any refusal: its fixed words, one symbol line and the world.
            let mut text = vec![0u8; 512 + symbols.len() + wdebug.len()];
            let status = crate::ffi::at_hybrid_stage1(
                bits,
                world.is_some(),
                world.unwrap_or("").as_bytes(),
                wdebug.as_bytes(),
                symbols.as_bytes(),
                &mut state,
                &mut text,
            )
            .unwrap();
            match status {
                0 => break,
                1 => return Err(String::from_utf8_lossy(&text[..state[17] as usize]).into_owned()),
                2 => {}
                _ => panic!("at_hybrid_stage1 refused the adapter's buffers"),
            }
            match state[21] {
                20 => {
                    symbols = tools.unstripped_symbols(HYBRID_LIB, options.unstripped_android.as_ref().unwrap())?;
                    unstripped_android_symbols = Some(symbols.clone());
                }
                21 => symbols = tools.unstripped_symbols(SURFACE_LIB, options.unstripped_surface.as_ref().unwrap())?,
                _ => panic!("at_hybrid_stage1 asked for an unknown host step"),
            }
        }
    }

