// Compare exactly the parser projection used by the two location readers.
#[allow(dead_code, unused_imports)]
mod k {
    include!(concat!(env!("LOC_WORK"), "/abi/loc.rs"));
}
use k as cli_k;
include!("adapter/definitions.rs");
include!("definition_bench.rs");
fn main() {
    if std::env::args().nth(1).as_deref() == Some("bench") {
        return definition_bench();
    }
    let mut accepted = 0;
    let mut refused = 0;
    let mut total = 0;
    for i in 0..1_000_000u32 {
        let mut src = format!("forma f{i}\n\n");
        let value = match i % 3 {
            0 => "inherit",
            1 => "#111111",
            _ => "length",
        };
        let kind = ["color", "length", "number"][(i / 3 % 3) as usize];
        if i & 8 == 0 {
            src.push_str(&format!("dials\n  d{i}: {kind} = {value}\n\n"));
        }
        src.push_str(&format!("theme\n  t{i} = d{i}\n"));
        if i & 16 != 0 {
            src.push_str("    when mode=b: #202020\n");
        }
        if i & 32 != 0 {
            src.push_str(&format!("  t{i} = t{i}\n"));
        }
        match i % 8 {
            0 => src.push_str("unknown\n"),
            1 => src.push_str("  broken\n"),
            2 => src = src.replace("forma ", ""),
            3 => src = src.replace('\n', "\r\n"),
            4 => src.push_str("  a = é\n"),
            5 => src.push_str("  a = \n"),
            6 => src.push_str("// symbols \" å\n"),
            _ => (),
        }
        let mut tmp = [0; 2048];
        let mut data = [0; 2048];
        let mut fields = [0; 256];
        let n = k::cli_loc_design(
            b"a.forma",
            src.as_bytes(),
            false,
            &mut [0; 2048],
            &mut [0; 256],
            &mut tmp,
            &mut data,
            &mut fields,
        )
        .unwrap();
        match exact_forma::parse(&src) {
            Err(errors) => {
                assert_eq!(n, -16, "{i} {src}");
                assert_eq!(
                    std::str::from_utf8(&tmp[..fields[0] as usize]).unwrap(),
                    format!("{errors:?}"),
                    "{i} {src}"
                );
                refused += 1;
            }
            Ok(d) => {
                assert_eq!(
                    n as usize,
                    d.tokens.len() + d.params.len() + d.dials.len(),
                    "{i} {src}"
                );
                let mut defs = Definitions::default();
                let mut rows = fields.chunks_exact(8);
                let base = i % 65536;
                defs.append(i, base, &fields[..n as usize * 8]).unwrap();
                assert_eq!(defs.tokens.len(), 6 * d.tokens.len());
                assert_eq!(defs.dials.len(), 6 * d.dials.len());
                assert_eq!(defs.aliases.len(), 2 * d.tokens.len());
                assert_eq!(defs.decls.len(), 2 * d.dials.len());
                let mut it = defs
                    .tokens
                    .chunks_exact(6)
                    .zip(defs.aliases.chunks_exact(2));
                let mut id = defs.dials.chunks_exact(6).zip(defs.decls.chunks_exact(2));
                let mut row = |name: &str, value: &str, line, col, tag, flag: bool| {
                    let r = rows.next().unwrap();
                    let bytes = |a: u32, b: u32| &data[a as usize..][..b as usize];
                    assert_eq!(bytes(r[0], r[1]), name.as_bytes(), "{i}");
                    assert_eq!(bytes(r[2], r[3]), value.as_bytes(), "{i}");
                    if tag != 6 {
                        let (values, xy) = if tag == 4 {
                            it.next().unwrap()
                        } else {
                            id.next().unwrap()
                        };
                        assert_eq!(values[0], i);
                        assert_eq!(bytes(values[1] - base, values[2]), name.as_bytes());
                        assert_eq!(bytes(values[3] - base, values[4]), value.as_bytes());
                        assert_eq!(values[5], u32::from(flag));
                        assert_eq!(xy, &[line, col]);
                    }
                    assert_eq!(&r[4..], &[line, col, tag, u32::from(flag)], "{i}");
                };
                for (group, tag) in [(&d.tokens, 4), (&d.params, 6)] {
                    for t in group {
                        row(
                            &t.name.value,
                            &t.value.value,
                            t.name.line,
                            t.name.col,
                            tag,
                            !t.whens.is_empty(),
                        );
                    }
                }
                for t in &d.dials {
                    row(
                        &t.name.value,
                        &t.value.value,
                        t.name.line,
                        t.name.col,
                        3,
                        t.kind.name() == "color",
                    );
                }
                accepted += 1;
            }
        }
        total += 1;
    }
    println!(r#"{{"total":{total},"accepted":{accepted},"refused":{refused}}}"#);
}
