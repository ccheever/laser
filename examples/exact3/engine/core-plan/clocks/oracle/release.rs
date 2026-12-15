#[allow(dead_code, unused_imports)]
mod k {
    include!("abi/clocks.rs");
}

fn main() {
    let mut cases = 0;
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
            let rust = english(&r).unwrap();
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
            assert_eq!(
                std::str::from_utf8(&buf[..n as usize]).unwrap(),
                rust,
                "{offset} {format}"
            );
            cases += 1;
        }
    }
    println!("{cases} release comparisons passed");
}
