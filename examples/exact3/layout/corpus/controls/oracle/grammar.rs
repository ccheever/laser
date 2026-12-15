pub fn differential() {
    use serde_json::{Value, json};
    assert_eq!(
        html(&C::div()),
        C::div().browser_html(),
        "control renderer bypass"
    );
    let controls = super::lc_cases();
    let mut measured = 0;
    let mut family = std::collections::BTreeSet::new();
    for c in &controls {
        assert_eq!(html(&c.root), c.root.browser_html(), "{}", c.name);
        assert_eq!(count(&c.root), c.root.count(), "{}", c.name);
        measured += count(&c.root);
        family.insert(c.family);
    }
    let mut state = 0x5eedfea75a097418u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as u32
    };
    let mut counts = [0usize; 9];
    for i in 0..1000000 {
        let n = if i % 2 == 0 { 6 } else { next() % 12 };
        let mut row: Vec<Value> = (0..n).map(|_| Value::from(next() as i32)).collect();
        let bad = match next() % 16 {
            0 => Some(json!(null)),
            1 => Some(json!(-2147483649i64)),
            2 => Some(json!(2147483648u64)),
            3 => Some(json!("0")),
            4 => Some(json!([1, [2]])),
            5 => Some(json!({"n":3})),
            6 => Some(json!(next() as f64)),
            7 => Some(json!(false)),
            _ => None,
        };
        if let Some(bad) = bad {
            if n > 0 {
                row[(next() % n) as usize] = bad
            }
        }
        let x = match i % 19 {
            0 => Value::Null,
            1 => json!({}),
            2 => json!(1.5),
            3 => json!("é"),
            _ => Value::Array(row),
        };
        let mut bytes = serde_json::to_vec(&x).unwrap();
        let predicted = super::client::frame(&x);
        assert_eq!(client(&bytes), predicted, "client {i} {x}");
        let bin = match predicted {
            Ok(None) => 0,
            Ok(Some(_)) => 1,
            Err(ref s) if s.starts_with("browser frame was") => 2,
            Err(ref s) if s.starts_with("invalid") => 3,
            _ => 4,
        };
        counts[bin] += 1;
        bytes.push(i as u8);
        let valid = std::str::from_utf8(&bytes).is_ok();
        if !valid {
            assert_eq!(
                k::lc_controls_client_frame(&bytes, &mut [0; 6]).unwrap(),
                -2
            )
        }
        counts[5 + valid as usize] += 1;
        let a = [next() as i32, next() as i32, next() as i32, next() as i32];
        let b = [next() as i32, next() as i32, next() as i32, next() as i32];
        let u = (i % 5 != 0).then_some(a);
        assert_eq!(union(u, b), super::read::union(u, b));
        let size_px = (next() % 1024) as i32;
        let borders = [(next() % 128) as i32, (next() % 128) as i32];
        let overflow = [a[0] % 1024, a[1] % 1024];
        let content = (i % 7 != 0).then_some((a[2], a[3]));
        let rev = i % 2 == 0;
        assert_eq!(
            control_extent(rev, size_px, borders, overflow, content),
            super::read::axis_extent(rev, size_px, borders, overflow, content)
        );
        if i < 65536 {
            let units = match i % 4 {
                0 => next(),
                1 => next() % 65536,
                2 => 64 * (next() % 65536),
                _ => i as u32,
            };
            let original = std::panic::catch_unwind(|| super::families::size(units));
            let actual = std::panic::catch_unwind(|| control_size(units));
            counts[7 + original.is_ok() as usize] += 1;
            assert_eq!(original.ok(), actual.ok());
            let frames = vec![
                None,
                Some(Frame::new(a, [b[0], b[1]], None)),
                None,
                Some(Frame::new(b, [a[0], a[1]], None)),
            ];
            assert_eq!(write(&frames), super::tests::write_frames(&frames));
            let c = C::div()
                .x(Extra::Wide("min-width", a[0]))
                .x(Extra::FlexFactor(rev, f32::from_bits(next())))
                .x(Extra::LineHeightUnits(a[1]))
                .child(C::span().text("A&<\t\n>\u{200f}💚"))
                .text("after")
                .x(Extra::AutoRatio(a[2] as u16, b[0] as u16))
                .x(Extra::Effect(Effect::Translate([
                    f32::from_bits(next()),
                    f32::from_bits(next()),
                ])));
            assert_eq!(html(&c), c.browser_html(), "markup {i}");
        }
    }
    assert!(counts.iter().all(|&n| n > 0));
    println!(
        "{}",
        json!({"controls":controls.len(),"families":family.len(),"measured":measured,"null_frame_type_unit_arity":counts[..5],"invalid_valid_utf8":counts[5..7],"refused_ok_sizes":counts[7..],"union_and_axis":counts[..5].iter().sum::<usize>(),"synthetic_pages_and_frame_sets":counts[7..].iter().sum::<usize>()})
    );
}
