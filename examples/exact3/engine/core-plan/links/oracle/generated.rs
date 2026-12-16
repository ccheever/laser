// Differential only. The harness appends the private Rust parse_view_box
// from the pin, unchanged. The other paths use the public production link.
#[path = "abi/production.rs"]
#[allow(dead_code)]
mod port;
use exact_core::scene_delta::columns::Kind;
use exact_core_plan::{Admission, COLUMNS, TAB_COLUMNS};
use exact_plan::{Value, builder::PlanBuilder};
use port::ffi as k;

fn advance(s: &mut u32) -> u32 {
    *s = s.wrapping_mul(1664525).wrapping_add(1013904223);
    *s
}

fn main() {
    let mut line = [0u8; 128];
    let mut ordinals = 0;
    for prop in 0..=u16::MAX {
        let want = (COLUMNS.store.line)(prop);
        let n = k::cp_links_unset_line(prop.into(), &mut line).unwrap() as usize;
        assert_eq!(&line[..n], want.as_bytes(), "unset_line({prop})");
        let kind = exact_core_plan::carried_kind(prop).map_or(255, |v| v as u32);
        assert_eq!(k::cp_carried_kind(prop.into()).unwrap(), kind, "kind({prop})");
        ordinals += 1;
    }
    let mut s = 0x16c0deu32;
    let plan = PlanBuilder::new(0, 0);
    let mut count = 0;
    let mut refused = 0;
    let mut malformed = 0;
    // Only K accepts arbitrary wire bytes. Keep the reviewer's exact
    // examples and generate every overflowing length at offset nine.
    let mut overflow = 0;
    let mut check_length = |wire: &[u8]| {
        let mut out = [37, 41, 43];
        assert_eq!(k::cp_links_state(wire, 0, 1, 2, &mut out).unwrap(), 1, "{wire:?}");
        assert_eq!(out, [37, 41, 43], "{wire:?}");
        overflow += 1;
    };
    check_length(&[1, 0, 0, 1, 0, 0xff, 0xff, 0xff, 0xff]);
    check_length(&[1, 0, 0, 1, 0, 0xfa, 0xff, 0xff, 0xff, b'A', b'B']);
    let mut parsed = 0;
    let mut removed = 0;
    let mut wire = Vec::new();
    let long = format!("1.{}1e+2", "0".repeat(1024));
    let parts = [
        "",
        "NaN",
        "-inf",
        "Infinity",
        "-0",
        "0",
        "1e-45",
        "1e-46",
        "+.25",
        "-2.1e+9",
        "1.",
        "1e",
        "0x2",
        "1_2",
        "1\0",
        "\u{3000}3",
        "1e9999999",
        "3.4028235e38",
        "3.4028236e38",
        "1.0000000596046448",
        &long,
    ];
    let sep = [
        ",", " ", ",\t", "\n", "\r", "\x0c", "\x0b", "  ,", "", "\u{a0}",
    ];
    for batch in 0..4096 {
        let mut session = exact_core::CoreSession::new(batch + 1);
        session
            .turn(|turn| {
                for _ in 0..256 {
                    let id = turn.create_text("test")?;
                    let a = advance(&mut s);
                    let b = advance(&mut s);
                    let token = parts[(a >> 8) as usize % parts.len()];
                    let decimal = format!("{}.{}e{}", a % 100, b, (a % 95) as i32 - 48);
                    let num = if b & 16 == 0 { token } else { &decimal };
                    let blank = sep[(b >> 8) as usize % sep.len()];
                    let v = match a % 8 {
                        0 => format!("0,0,1,{num}"),
                        1 => format!("{num}{blank}0,1,2"),
                        2 => format!("0,1,{num},3,4"),
                        3 => format!("0{blank}2,3"),
                        4 => format!("0,1,{decimal},{decimal}"),
                        5 => format!("0 0 1{blank}{num}"),
                        6 => format!("{blank},0,,0,1,2,{blank}"),
                        _ => format!("{num} 0 {token} 3"),
                    };
                    let want = parse_view_box(&v).map_or(0, |(w, h)| {
                        ((w.to_bits() as u64) << 32) | h.to_bits() as u64
                    });
                    assert_eq!(k::cp_links_view_box(v.as_bytes()).unwrap(), want, "{v:?}");
                    parsed += u32::from(want != 0);
                    let mut result = [0; 4];
                    assert_eq!(
                        k::cp_publish(122, 3, true, 0, v.as_bytes(), &mut result).unwrap(),
                        0,
                        "{v:?}"
                    );
                    assert_eq!(
                        result,
                        [1, u32::from(want != 0), (want >> 32) as u32, want as u32],
                        "{v:?}"
                    );
                    let now = format!("{blank}{num}{blank}");
                    for (p, kind, x) in [
                        (5, Kind::Bool, Value::Bool(a & 1 == 1)),
                        (13, Kind::Int, Value::Number((b as i32) as f64)),
                        (14, Kind::Float, Value::Number(f32::from_bits(a) as f64)),
                        (256, Kind::Str, Value::from(now)),
                        (
                            257,
                            Kind::Str,
                            Value::from(if a & 64 == 0 { "0" } else { "-0.001" }),
                        ),
                        (
                            258,
                            Kind::Str,
                            Value::from(if b & 64 == 0 { "1" } else { token }),
                        ),
                    ] {
                        assert!((COLUMNS.publish)(
                            COLUMNS.store,
                            turn,
                            id,
                            p,
                            kind,
                            Some(&x)
                        )?);
                    }
                    let name = (COLUMNS.store.line)((a % 334) as u16);
                    let prop = name
                        .strip_prefix("invalid ")
                        .unwrap()
                        .strip_suffix(" value; unset")
                        .unwrap();
                    let key = match (b >> 16) % 6 {
                        0 => format!("prop.{prop}x"),
                        1 => format!("prop.{num}"),
                        2 => "navigation.tab-panel".into(),
                        3 => format!("prop{blank}{prop}"),
                        _ => format!("prop.{prop}"),
                    };
                    let tab = b & 256 != 0;
                    let mut adm = Admission::default();
                    adm.count(key.clone(), 1, false);
                    let link = if tab { TAB_COLUMNS } else { COLUMNS };
                    (link.admit)(plan.plan(), &mut adm);
                    let gone = !adm.missing.contains_key(&key);
                    assert_eq!(
                        k::cp_links_remove(key.as_bytes(), tab).unwrap(),
                        gone,
                        "{key:?} tab={tab}"
                    );
                    removed += u32::from(gone);
                }
                Ok(())
            })
            .unwrap();
        let reader = session.reader();
        for i in 0..reader.len() {
            let p = reader.node_at(i).unwrap().properties;
            wire.clear();
            p.carried().unwrap().encode(&mut wire);
            let flags = (COLUMNS.flags)(&p, 0, [1, 2]);
            let (bits, n) = (COLUMNS.state)(&p);
            let mut out = [0; 3];
            assert_eq!(
                k::cp_links_state(&wire, 0, 1, 2, &mut out).unwrap(),
                0,
                "{wire:?}"
            );
            assert_eq!(out, [flags, bits, n], "{wire:?}");
            let cut = advance(&mut s) as usize % wire.len();
            assert_eq!(
                k::cp_links_state(&wire[..cut], 0, 1, 2, &mut out).unwrap(),
                1,
                "{:?}",
                &wire[..cut]
            );
            assert_eq!(out, [flags, bits, n]);
            refused += 1;
            let mut oversized = [1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0];
            oversized[5..9].copy_from_slice(&(u32::MAX - (count % 9)).to_le_bytes());
            oversized[9..].copy_from_slice(&(count as u16).to_le_bytes());
            check_length(&oversized[..9 + (count as usize % 3)]);
            let byte = i as u8;
            if byte > 3 {
                wire[4] = byte;
                assert_eq!(
                    k::cp_links_state(&wire, 0, 1, 2, &mut out).unwrap(),
                    1,
                    "{wire:?}"
                );
                malformed += 1;
            }
            if byte >= 128 {
                let invalid = [0, b' ', byte];
                assert!(std::str::from_utf8(&invalid).is_err());
                assert_eq!(
                    k::cp_publish(122, 3, true, 0, &invalid, &mut [0; 4]).unwrap(),
                    1,
                    "{invalid:?}"
                );
            }
            count += 1;
        }
    }
    println!("{count} {parsed} {removed} {refused} {malformed} {ordinals} {overflow}");
}
