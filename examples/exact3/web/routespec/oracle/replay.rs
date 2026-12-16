include!("abi/webjoined.rs");
fn main() {
    let data = std::fs::read(std::env::args().nth(1).unwrap()).unwrap();
    let mut count = 0;
    let mut failed = 0;
    let mut rest = data.as_slice();
    fn field<'a>(d: &mut &'a [u8]) -> &'a [u8] {
        let n = u32::from_le_bytes(d[..4].try_into().unwrap()) as usize;
        let field = &d[4..4 + n];
        *d = &d[4 + n..];
        field
    }
    while !rest.is_empty() {
        let op = rest[0];
        rest = &rest[1..];
        let d = field(&mut rest);
        let expected = field(&mut rest);
        let mut space = vec![0; d.len() * 20 + 128];
        let mut temp = vec![0; expected.len() + 1024];
        let mut dst = vec![0; expected.len()];
        let len = match op {
            0 => web_route_codec_emit(d, &mut space, &mut temp, &mut dst),
            1 | 2 => web_routespec_names(d, (op - 1) as u32, &mut dst),
            3 => {
                dst[0] = web_routespec_features(d, 0).unwrap().try_into().unwrap();
                Ok(1)
            }
            4 => web_routespec_guard_expr(d, &mut temp, &mut dst),
            5 => web_route_codec_read(d, &mut dst),
            6 => web_routespec_guards(d, &mut temp, &mut dst),
            7..=10 => web_routespec_locations(d, (op - 7) as u32, u32::MAX, &mut dst),
            11 => {
                dst[0] = expected[0];
                let result = web_url_inputs_read(d, expected[0]).unwrap();
                if result < 0 {
                    eprintln!(
                        "read {result}, expected {expected:?} tail {:?}",
                        &d[d.len() - 9..]
                    );
                }
                dst[1] = result.try_into().unwrap_or(255);
                Ok(2)
            }
            12 => web_routespec_hrefs(d, &mut dst),
            13 | 14 => web_routespec_names(d, (op - 11) as u32, &mut dst),
            15 => {
                let bits = web_routespec_features(d, 1).unwrap();
                assert!(bits >= 0);
                dst[0] = (bits & 1) as u8;
                Ok(1)
            }
            16 => {
                let code = web_url_inputs_read(d, 0).unwrap();
                assert!(code >= 0);
                dst[0] = (code != 0) as u8;
                Ok(1)
            }
            17 => {
                let mut site = [0; 4];
                dst[0] = match web_routespec_hrefs(d, &mut site).unwrap() {
                    0 => 0,
                    4 => 1,
                    -4 => 2,
                    other => panic!("href {other}"),
                };
                Ok(1)
            }
            18 => {
                let mut site = [7u32];
                let code = web_routespec_admit(d, expected[0], &mut site).unwrap();
                dst[0] = expected[0];
                dst[1] = code.try_into().unwrap_or(255);
                dst[2..6].copy_from_slice(&site[0].to_le_bytes());
                Ok(6)
            }
            19 => {
                let reason = u32::from_le_bytes(d[..4].try_into().unwrap());
                let site = u32::from_le_bytes(d[4..8].try_into().unwrap());
                web_routespec_diagnose(reason, site, &d[8..], &mut dst)
            }
            _ => panic!("unexpected operation {op}"),
        }
        .unwrap();
        if len != expected.len() as i64 || dst != expected {
            let i = dst.iter().zip(expected).take_while(|(x, y)| x == y).count();
            let range = i.saturating_sub(18)..(i + 55).min(dst.len());
            eprintln!(
                "vector {count} op {op}: len {len} vs {} at {i}\nK {:?}\nR {:?}",
                expected.len(),
                String::from_utf8_lossy(&dst[range.clone()]),
                String::from_utf8_lossy(&expected[range])
            );
            failed += 1;
        }
        count += 1;
    }
    println!("{count} vectors, {failed} failed");
    assert_eq!(failed, 0);
}
