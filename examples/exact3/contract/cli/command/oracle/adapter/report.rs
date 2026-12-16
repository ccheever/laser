        let pack = |rows: &[contract::CompileError]| {
            let mut buf = Vec::new();
            for row in rows {
                buf.extend(row.to_json().bytes());
                buf.push(0);
            }
            buf
        };
        let errors = pack(errors);
        let warnings = pack(warnings);
        let mut dst = vec![0; errors.len() + warnings.len() + 3];
        let n = crate::k_build_flow::cli_build_report(&errors, &warnings, false, &mut dst).unwrap();
        assert!(n >= 0);
        print!("{}",std::str::from_utf8(&dst[..n as usize]).unwrap());
