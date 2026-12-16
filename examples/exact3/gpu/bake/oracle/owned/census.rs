pub fn census(n: usize, emit: bool) {
    use crate::{ffi, hex, list};
    use exact_gpu_device::VertexStep;
    let mut seed = 426538u32;
    for i in 0..n {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let layout = [VertexLayout {
            stride: (seed as u64) + 1,
            step: VertexStep::Vertex,
            attributes: vec![],
        }];
        let text = match i % 6 {
            0 => String::new(),
            1 => "\r\n\0".to_owned(),
            2 => "🌲 alpha".to_owned(),
            3 => "fn f(){/*a\n/*b*/ */}".to_owned(),
            _ => format!("//{seed}"),
        };
        let a = sha256(text.as_bytes());
        let make = |wgsl, vertices| ShaderRequest {
            wgsl,
            vertices,
            source_sha256: a,
        };
        let mut rows = vec![
            make(text.as_str(), &[]),
            make(&text, &layout),
            make(&text, &[]),
        ];
        match i % 5 {
            1 => rows[0].source_sha256[if emit { 10 } else { i % 32 }] ^= 1,
            2 => rows[1].wgsl = "changed",
            3 => rows.clear(),
            _ => rows.push(ShaderRequest {
                wgsl: "other",
                vertices: &[],
                source_sha256: sha256(b"other"),
            }),
        }
        let mut ledger = GameShaderLedger::new();
        for k in ["", "a", "b", "c", "世界"] {
            ledger.insert(k, vec![]);
        }
        let game = match i % 7 {
            0 => "absent",
            1 => "",
            2 => "a",
            3 => "世界",
            4 => "\0",
            5 => "b",
            _ => "c",
        };
        if let Some(value) = ledger.get_mut(game) {
            *value = rows;
        }
        let mut names = Vec::new();
        let mut ends = Vec::new();
        for key in ledger.keys() {
            names.extend(key.as_bytes());
            ends.push(names.len() as u32);
        }
        let id = ledger
            .keys()
            .position(|&k| k == game)
            .map_or(u32::MAX, |i| i as u32);
        let rows = ledger.get(game).map(Vec::as_slice).unwrap_or_default();
        let bytes = ledger_bytes(rows);
        let mut jobs = Vec::new();
        let (code, error) = match select(&ledger, game) {
            Ok(plan) => {
                for m in plan.0.values() {
                    for (k, l) in m.layouts.values().enumerate() {
                        let j = rows
                            .iter()
                            .position(|r| r.wgsl == m.wgsl && r.vertices == *l)
                            .unwrap();
                        jobs.extend([j as u32, if k == 0 { m.layouts.len() as u32 } else { 0 }]);
                    }
                }
                ((jobs.len() / 2) as u64, String::new())
            }
            Err(e) => (
                (if e.contains("unknown shader") {
                    1u64
                } else if e.contains("stale source") {
                    2
                } else {
                    assert!(e.contains("conflicting source"));
                    3
                }) << 32,
                e,
            ),
        };
        if emit {
            println!(
                "census {} {} {} {id} {} {code} {} {}",
                hex(&names),
                list(&ends),
                hex(game.as_bytes()),
                hex(&bytes),
                list(&jobs),
                hex(error.as_bytes())
            );
        } else {
            assert_eq!(
                ffi::gb_lookup(&names, &ends, game.as_bytes()).unwrap(),
                id,
                "{game}"
            );
            let mut result = [0; 12];
            assert_eq!(
                ffi::gb_census(id != u32::MAX, &bytes, &mut result).unwrap(),
                code,
                "{game} {bytes:?}"
            );
            if code >> 32 != 0 {
                let mut out = [0; 144];
                let len =
                    ffi::gb_census_error((code >> 32) as u32, game.as_bytes(), &mut out).unwrap();
                assert_eq!(&out[..len as usize], error.as_bytes(), "{error}");
            } else {
                assert_eq!(&result[..jobs.len()], jobs, "{game} {bytes:?}");
            }
            let mut key = [0; 32];
            assert!(ffi::gb_key(text.as_bytes(), &mut key).unwrap());
            assert_eq!(
                key,
                exact_gpu_manifest::shader_text_key(&text).0,
                "{text:?}"
            );
        }
    }
    if !emit {
        println!("ledger_lookup {n}\nledger_plan {n}\nshader_key {n}");
    }
}
