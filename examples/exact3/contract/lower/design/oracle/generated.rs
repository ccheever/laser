// Appended only to the reference copy. No production Rust body is patched.
#[test]
fn design_generated() {
    use crate::ffi;
    let mut seed = 1121u32;
    let mut checked = 0;
    let mut panics = 0;
    let limit = 1.0f64 - 1e-9;
    let special = [
        0,
        (-0.0f64).to_bits(),
        f64::NEG_INFINITY.to_bits(),
        f64::INFINITY.to_bits(),
        f64::NAN.to_bits(),
        1,
        u64::MAX,
        limit.to_bits() - 1,
        limit.to_bits(),
        limit.to_bits() + 1,
    ];
    let mut invalid = 0;
    let design =
        exact_forma::parse("forma t\n\ntheme\n  ink = #123456\n  label = #ffffff\n").unwrap();
    let names = [
        "",
        "ink",
        "Ink",
        "label",
        "-exact-label",
        "a.b",
        "é",
        "_a.0",
        "a",
        "💧",
        "--",
        "LinkText",
        "var(--exact-accent,)",
        "w",
        "color(--brand 1 0 0)",
        "ink.x",
    ];
    let axes = vec![(
        "tone".to_owned(),
        vec!["day".to_owned(), "night".to_owned()],
    )];
    let pack = super::design_packet::pack_axes(&axes);
    let mut message = [0u8; 1024];
    for case in 0..1_000_000u32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let head = names[(seed >> 28) as usize];
        let tail = names[((seed >> 8) & 15) as usize];
        let sep = char::from((case & 127) as u8);
        let name = format!("{head}{sep}{tail}");
        let input = match seed % 8 {
            0 => format!("rgb({name})"),
            1 => format!("outer(hsl({head}),rgb({tail}))"),
            2 => format!("light-dark(ink, rgb({tail}))"),
            3 => format!("rgb({name}"),
            4 => format!("rgb({head})\nrgb({head})"),
            5 => format!("color-mix(in srgb, {name},ink)"),
            6 => format!(
                "a{}ink{}",
                "(".repeat((case % 10) as usize),
                ")".repeat((seed % 12) as usize)
            ),
            _ => name.clone(),
        };
        let mut ranges = [0u32; 256];
        let count = ffi::cl_theme_scan_words(input.as_bytes(), &mut ranges).unwrap() as usize;
        let slice = |p: &[u32]| &input[p[0] as usize..(p[0] + p[1]) as usize];
        assert!(
            count <= ranges.len() / 2
                && ranges[..2 * count]
                    .chunks_exact(2)
                    .map(slice)
                    .eq(words(&input)),
            "words {case} {input:?}"
        );
        assert_eq!(
            ffi::cl_theme_scan_dotted_name(name.as_bytes()).unwrap(),
            dotted_name(&name),
            "name {case} {name:?}"
        );
        let role = super::role_named(&name);
        let code = ffi::cl_theme_role_named(name.as_bytes(), &mut message).unwrap();
        assert_eq!(
            code >> 32,
            role.as_ref().map_or(u32::MAX, |r| u32::from(r.0)) as u64,
            "role {case} {name:?}"
        );
        if let Some((_, row)) = role {
            assert_eq!(
                &message[..code as u32 as usize],
                row.as_bytes(),
                "role {case} {name:?}"
            );
        }
        let bits = special
            .get(case as usize)
            .copied()
            .unwrap_or((u64::from(seed) << 32) | u64::from(seed.rotate_left(19)));
        let mut row = [0u32; 8];
        row[7] = 2;
        let mut selected = [0u32; 3];
        assert_eq!(
            ffi::cl_theme_scheme_job(
                u64::from(seed),
                1,
                1,
                &row,
                &[1, bits, 1, 1f64.to_bits()],
                &[42, 9, 99],
                &mut [0; 5],
                &mut selected
            )
            .unwrap(),
            1
        );
        assert_eq!(
            selected,
            [42, if f64::from_bits(bits) >= limit { 9 } else { 99 }, 1],
            "alpha {bits:x}"
        );
        let read = Read {
            literals: vec![(input.clone(), Span::point(9, 1), case & 1 != 0)],
            computed: false,
            computed_measure: false,
            folded: Default::default(),
            rows: vec![],
            left: Default::default(),
        };
        let expected = std::panic::catch_unwind(|| read.bind(&design));
        let pool = format!("inklabel{input}");
        let mut merged = [0u32; 256];
        let mut rows = [0u32; 128];
        let mut chosen = [0u32; 32];
        let answer = ffi::cl_theme_scan_read(
            pool.as_bytes(),
            &[3, 8, pool.len() as u32],
            &[(case & 1) as u8],
            &mut [0; 1024],
            &mut [0; 256],
            &mut ranges,
            &mut merged,
            &mut rows,
            &mut [0; 32],
            &mut [0; 32],
            &mut [0; 32],
            &mut chosen,
        )
        .unwrap();
        assert_ne!(answer, u64::MAX);
        if let Ok(expected) = expected {
            let (n, m) = ((answer >> 32) as usize, answer as u32 as usize);
            assert_eq!(
                (n, m),
                (expected.words.len(), expected.synthetic.len()),
                "read {case} {input:?}"
            );
            let text = |p: &[u32]| &pool[p[0] as usize..(p[0] + p[1]) as usize];
            assert!(
                merged[..2 * n]
                    .chunks_exact(2)
                    .map(text)
                    .eq(expected.words.iter().map(String::as_str)),
                "set {case} {input:?}"
            );
            for (&id, want) in chosen[..m].iter().zip(&expected.synthetic) {
                let row = &rows[id as usize * 3..][..3];
                assert_eq!(
                    (text(row), row[2]),
                    (want.expr.as_str(), 0),
                    "expr {case} {input:?}"
                );
            }
        } else {
            assert_eq!(answer, u64::MAX - 1, "reference panic {case} {input:?}");
            let payload = expected.err().unwrap();
            let msg = payload.downcast_ref::<String>().unwrap();
            assert!(msg.contains("is not a char boundary"), "{msg}");
            panics += 1;
        }
        let diagnostic = format!(
            "{head} line {} {name} line 00{seed}",
            (seed >> 4) + 268435456
        );
        let n = ffi::cl_package_unband(diagnostic.as_bytes(), &mut message).unwrap();
        assert_eq!(
            &message[..n as usize],
            super::packages::unband(&diagnostic).as_bytes(),
            "unband {case} {diagnostic:?}"
        );
        let package = format!("{head}/{tail}{sep}");
        let pos = ffi::cl_theme_packages_namespace(package.as_bytes()).unwrap();
        assert_eq!(
            &package[pos as usize..],
            super::packages::namespace(&package),
            "ns {case} {package:?}"
        );
        let pins = match case % 6 {
            0 => format!("tone=day, {name}"),
            1 => format!("tone:{name}"),
            2 => format!("{head}={tail}"),
            3 => "tone=night".to_string(),
            4 => format!("tone={name}"),
            _ => name,
        };
        let size =
            ffi::cl_theme_check_pins(pins.as_bytes(), &pack, &mut [0], &mut message).unwrap();
        assert_eq!(
            &message[..size as usize],
            super::check_pins(&pins, &axes)
                .err()
                .unwrap_or_default()
                .as_bytes(),
            "pin {case} {pins:?}"
        );
        let mut owners = [0u8; 4];
        let texts = [head, tail, head, tail];
        let strict = [0, 0, 1, (case % 2) as u8];
        let mut unique = std::collections::HashSet::new();
        let mut bytes = Vec::new();
        let mut ends = [0; 4];
        let mut expected = [0; 4];
        for (i, text) in texts.into_iter().enumerate() {
            bytes.extend_from_slice(text.as_bytes());
            ends[i] = bytes.len() as u32;
            expected[i] = u8::from(unique.insert((text, strict[i])));
        }
        let count = ffi::cl_theme_literal_owners(
            u64::from(seed) << 32,
            &bytes,
            &ends,
            &strict,
            &mut [0; 32],
            &mut [0; 16],
            &mut owners,
        )
        .unwrap();
        assert_eq!(
            (count as usize, owners),
            (unique.len(), expected),
            "owners {case}"
        );
        let bad = [case as u8, 0xff];
        assert_eq!(
            ffi::cl_theme_scan_words(&bad, &mut ranges).unwrap(),
            u32::MAX
        );
        assert_eq!(
            ffi::cl_package_unband(&bad, &mut message).unwrap(),
            u32::MAX
        );
        assert_eq!(
            ffi::cl_theme_keys(&bad, &[2], &[0], &mut [0; 4], &mut [0], &mut [0]).unwrap(),
            u32::MAX
        );
        invalid += 1;
        checked += 1;
    }
    println!("DESIGN_GENERATED {checked} {invalid} {panics}");
}
