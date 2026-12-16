#[allow(dead_code, unused_imports)]
mod k {
    include!("abi/clocks.rs");
}

fn outcome(f: impl FnOnce() -> String + std::panic::UnwindSafe) -> Result<String, String> {
    std::panic::catch_unwind(f).map_err(|error| {
        error
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| error.downcast_ref::<String>().cloned())
            .unwrap()
    })
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut cases = 0;
    let mut panics = 0;
    for offset in [1e30, f64::INFINITY, -1e30, f64::NEG_INFINITY, 0.] {
        for format in FORMATS {
            let r = TimeRequest {
                datetime: 0.,
                now: if *format == "relative" {
                    f64::INFINITY
                } else {
                    0.
                },
                format,
                locale: "en-US",
                time_zone: "UTC",
                utc_offset: offset,
            };
            let rust = outcome(|| english(&r).unwrap());
            let rendered = outcome(|| {
                host_overflow(
                    k::cp_clocks_format_status(r.datetime, r.now, offset, format.as_bytes())
                        .unwrap(),
                );
                let mut buf = [0; 64];
                let n = k::cp_clocks_format_into(
                    &mut buf,
                    r.datetime,
                    r.now,
                    offset,
                    format.as_bytes(),
                    false,
                )
                .unwrap();
                String::from_utf8(buf[..n as usize].to_vec()).unwrap()
            });
            assert_eq!(rendered, rust, "{offset} {format}");
            let staged = outcome(|| {
                let mut rows = [0; 14];
                let mut bytes = [0; 320];
                let mut effects = [0; 7];
                for (op, value) in [(0, "time"), (1, ""), (2, *format)] {
                    assert_eq!(
                        k::cp_live_times_write(
                            &mut rows,
                            &mut bytes,
                            5,
                            op,
                            true,
                            0,
                            value.as_bytes()
                        ),
                        Ok(0)
                    );
                }
                let meta = [0, offset.to_bits(), 0, 0];
                let code = k::cp_live_times_stage_context(
                    &mut rows,
                    &mut bytes,
                    &mut effects,
                    r.now,
                    &[0; 4],
                    &meta,
                    b"",
                    b"",
                    true,
                )
                .unwrap();
                assert!(matches!(code, 0 | 3 | 4));
                host_overflow(code);
                String::from_utf8(bytes[..rows[9] as usize].to_vec()).unwrap()
            });
            assert_eq!(staged, rust, "stage {offset} {format}");
            panics += usize::from(rust.is_err());
            cases += 1;
        }
    }
    println!("{cases} comparisons passed, {panics} matching panics");
}
