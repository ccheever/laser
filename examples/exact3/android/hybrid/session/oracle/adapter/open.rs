        #[cfg(feature = "ibex-carrier")]
        let carrier = core_engine::open_ibc_carrier(&engine, ibc)?;
        #[cfg(not(feature = "ibex-carrier"))]
        core_engine::refuse_unlinked_ibc(&engine, ibc)?;
        let options = session_loan::open(insets, kept);
        let next = |op, ok| ah_k::ah_lib_boot_with_kept_and_ibc(op, &options, ok).unwrap();
        let mut op = next(0, true);
        loop {
            let result = match op {
                1 => {
                    let _ = engine.resize_with_insets(viewport, insets);
                    Ok(())
                }
                2 => engine.open("/").map(|_| ()).map_err(|e| format!("open /: {e:?}")),
                3 => engine.open_kept("/", kept.unwrap()).map(|_| ()).map_err(|e| format!("open_kept /: {e:?}")),
                4 => break,
                _ => unreachable!(),
            };
            op = next(op, result.is_ok());
            if op == 0 { return Err(result.unwrap_err()); }
        }
        let mut out = Self::from_engine(engine);
        #[cfg(feature = "ibex-carrier")]
        { out.ibex = carrier; }
        assert_eq!(next(op, true), 5);
        out.pump_loader(0);
        assert_eq!(next(5, true), 6);
        Ok(out)
