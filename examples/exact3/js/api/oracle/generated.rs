use exact_js_api::*;
use exact_plan::Value;
mod k {
    include!(env!("K_ABI"));
}
fn next(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    *seed
}
fn value(data: &mut Vec<u8>, seed: &mut u32, depth: u32) {
    let pick = next(seed) >> 16;
    let tag = (pick % if depth > 3 { 5 } else { 8 }) as u8;
    data.push(tag);
    match tag {
        0 => {
            data.extend(next(seed).to_le_bytes());
            data.extend(next(seed).to_le_bytes());
        }
        1 => data.push(pick as u8),
        2 => {
            let s = [
                "",
                "\0",
                "a\r\nb",
                "é🦀",
                "e\u{301}",
                "\u{10ffff}",
                "\u{7f}",
            ][pick as usize % 7];
            data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
            data.extend(s.as_bytes());
        }
        5 => value(data, seed, depth + 1),
        6 | 7 => {
            let count = (next(seed) >> 21) % 4;
            data.extend(count.to_le_bytes());
            for _ in 0..count {
                value(data, seed, depth + 1)
            }
        }
        _ => (),
    }
}
fn canonical(data: &[u8], nodes: &[u64]) -> Vec<u8> {
    let mut out = Vec::new();
    for row in nodes.chunks_exact(2) {
        let t = u8::try_from(row[0]).unwrap();
        let x = row[1];
        out.push(t);
        match t {
            0 => out.extend(x.to_le_bytes()),
            1 => out.push(u8::try_from(x).unwrap()),
            2 => {
                let start = (x & 0xffffffff) as usize;
                let n = u32::try_from(x >> 32).unwrap();
                out.extend(n.to_le_bytes());
                out.extend(&data[start..start + n as usize]);
            }
            3..=5 => assert_eq!(x, 0),
            6 | 7 => out.extend(u32::try_from(x).unwrap().to_le_bytes()),
            _ => panic!("invalid K node"),
        }
    }
    out
}
fn main() {
    let mut seed = 0x5eed137u32;
    let mut data = Vec::new();
    let mut nodes = Vec::new();
    let mut passed = 0;
    let mut success = 0;
    for i in 0..1_000_000u32 {
        data.clear();
        let n = (next(&mut seed) >> 16) % 5;
        data.push(6);
        data.extend(n.to_le_bytes());
        for _ in 0..n {
            value(&mut data, &mut seed, 0);
        }
        let j = next(&mut seed) as usize % data.len();
        match i % 16 {
            0 => data[0] = (i / 16) as u8,
            1 => data.truncate(j),
            2 => data.extend([0, 255]),
            3 => {
                data[1..5].copy_from_slice(&1u32.to_le_bytes());
                data.insert(5, (i / 16) as u8);
            }
            4 => data[j] ^= (seed >> 21) as u8,
            5 => {
                data.clear();
                data.extend([6, 1, 0, 0, 0]);
                data.extend(std::iter::repeat_n(
                    5,
                    [0, 1, 62, 63, 64, 65, 128][seed as usize % 7],
                ));
                data.push(3);
            }
            6 => {
                data.clear();
                data.extend([6, 1, 0, 0, 0, 2, 2, 0, 0, 0]);
                data.extend((seed as u16).to_le_bytes());
            }
            7 => data[1..5].copy_from_slice(
                &[0, 1, 65536, 1_000_000, u32::MAX][seed as usize % 5].to_le_bytes(),
            ),
            8 => {
                data.clear();
                data.extend([6, 1, 0, 0, 0, 0]);
                data.extend(
                    [
                        f64::INFINITY,
                        f64::NEG_INFINITY,
                        f64::NAN,
                        -0.0,
                        0.0,
                        f64::MIN_POSITIVE,
                        f64::from_bits(1),
                        -f64::from_bits(1),
                    ][(i / 16) as usize % 8]
                        .to_le_bytes(),
                )
            }
            _ => (),
        }
        let expected = decode_arg_list(&data);
        nodes.resize(data.len() * 2, 0);
        let text = match &expected {
            Ok(v) => {
                success += 1;
                Some(Value::list(v.clone()).to_bytes())
            }
            Err(_) => None,
        };
        let n = k::ja_node_count(&data).unwrap() as usize;
        assert_eq!(n != 0, expected.is_ok(), "sizing {i} {data:?}");
        let mut tags = vec![0; n];
        let mut values = vec![0; n];
        if n != 0 {
            assert_eq!(
                k::ja_plan_columns(&data, &mut tags, &mut values).unwrap() as usize,
                n,
                "columns {i} {data:?}"
            );
            let tape: Vec<_> = tags
                .iter()
                .zip(values)
                .flat_map(|(&tag, value)| [u64::from(tag), value])
                .collect();
            assert_eq!(
                text.as_ref(),
                Some(&canonical(&data, &tape)),
                "columns {i} {data:?}"
            );
        }
        for (path, decode) in [
            ("portable", k::ja_decode as fn(&[u8], &mut [u64]) -> _),
            ("plan", k::ja_plan_decode),
        ] {
            let count = decode(&data, &mut nodes)
                .unwrap_or_else(|e| panic!("{path} {i} {data:?}: {e:?}"))
                as usize;
            if count != 0 {
                assert_eq!(
                    text.as_ref(),
                    Some(&canonical(&data, &nodes[..count * 2])),
                    "{path} {i} {data:?}"
                );
            } else {
                let mut out = [0; 128];
                let n = k::ja_render(3, 9, 0, &[], &[], &mut out).unwrap();
                assert_eq!(
                    expected,
                    Err(RuntimeFault::BadArguments {
                        detail: String::from_utf8(out[..n as usize].to_vec()).unwrap()
                    }),
                    "{path} {i} {data:?}"
                );
            }
        }
        let row = EXECUTION_MODE_GLOBALS[seed as usize % EXECUTION_MODE_GLOBALS.len()];
        let extra = format!("{}\0{:08x}", row.name, seed);
        let name = match i % 5 {
            0 => "",
            1 => &extra,
            2 => "\n🦀",
            _ => row.name,
        };
        let m = [
            ExecutionMode::StatelessCall,
            ExecutionMode::StatefulActor,
            ExecutionMode::BuildBake,
            ExecutionMode::DrivenVerify,
        ][i as usize % 4];
        let actor = seed & 4096 != 0;
        assert_eq!(
            global_access(name, m, actor) as u32,
            k::ja_global_access(name.as_bytes(), m as u32, actor).unwrap(),
            "global {name:?} {m:?} {actor}"
        );
        // Cycle through every five-column rule in every mode and context.
        use GlobalAccess::*;
        let mut code = (i / 8) % 3125;
        let columns: [GlobalAccess; 5] = std::array::from_fn(|_| {
            let digit = code % 5;
            code /= 5;
            [
                Allowed,
                MarkedTaintsBuild,
                OptInManifest,
                GrantChecked,
                Forbidden,
            ][digit as usize]
        });
        let custom = GlobalRule {
            name: row.name,
            stateless: columns[0],
            actor: columns[1],
            build_bake: columns[2],
            driven_verify_stateless: columns[3],
            driven_verify_actor: columns[4],
        };
        let context = i & 4 != 0;
        assert_eq!(
            custom.access(m, context) as u32,
            k::ja_row_access(&columns.map(|x| x as u8), m as u32, context).unwrap(),
            "{custom:?} {m:?} {context}"
        );
        passed += 1;
    }
    println!("decode_arg_list {passed} {success}");
    println!("access {passed} {passed}");
    println!("global_access {passed} {passed}");
}
