mod k {
    include!("abi/paint.rs");
}

// Identical tail of capture_framebuffer after Command::output.
// The test checks the extracted text against the stock source.
fn framebuffer(raw: Vec<u8>) -> Framebuffer {
    assert!(raw.len() >= 16, "screencap output too short: {}", raw.len());
    let width = u32::from_le_bytes(raw[0..4].try_into().unwrap()) as usize;
    let height = u32::from_le_bytes(raw[4..8].try_into().unwrap()) as usize;
    let pixel_bytes = width * height * 4;
    assert!(
        raw.len() >= pixel_bytes + 12,
        "screencap truncated: got {}, need at least {} ({}x{})",
        raw.len(),
        pixel_bytes + 12,
        width,
        height
    );
    let header_len = raw.len() - pixel_bytes;
    assert!(
        header_len == 12 || header_len == 16,
        "unexpected screencap header size {header_len} for {width}x{height}"
    );
    Framebuffer {
        width,
        height,
        rgba: raw[header_len..].to_vec(),
    }
}

fn tree_oracle(xml: &str) -> (Vec<AxNode>, bool) {
    let nodes = parse_uiautomator_xml(xml);
    let (rows, bytes, hidden) = read_tree(xml, 5, nodes.len());
    for (n, r) in nodes.iter().zip(rows[14..].chunks_exact(14)) {
        assert_eq!(field(&bytes, r, 0), n.resource_id.as_bytes(), "{xml:?}");
        assert_eq!(field(&bytes, r, 4), n.text.as_bytes(), "{xml:?}");
        assert_eq!(bounds(r), n.bounds, "{xml:?}");
    }
    let clean = RegionSample {
        total: 1,
        clean_bg_pixels: 1,
        red_pixels: 0,
        blue_pixels: 0,
        teal_pixels: 0,
    };
    assert_eq!(
        hidden,
        verify_active_route_paint("detail", clean, &nodes).is_ok(),
        "{xml:?}"
    );
    (nodes, hidden)
}

fn apply(raw: Vec<u8>, rect: [i32; 4], strip: bool, xml: &str) {
    let (nodes, hidden) = tree_oracle(xml);
    let mut actual = [u64::MAX; 11];
    let rc = k::ah_flight_paint(&raw, &rect, strip, hidden, &mut actual);
    let [l, t, r, b] = rect;
    let expected = std::panic::catch_unwind(|| {
        let fb = framebuffer(raw.clone());
        sample_region(&fb, (l, if strip { b.wrapping_sub(80) } else { t }, r, b))
    });
    let Ok(sample) = expected else {
        assert!(matches!(rc, Ok(1..=4)), "{rc:?} {rect:?} {raw:?}");
        return;
    };
    assert_eq!(rc, Ok(0), "{rect:?} {strip} {raw:?}");
    let verdict = match verify_active_route_paint("detail", sample, &nodes) {
        Ok(()) => 0,
        Err(s) if s.starts_with("inactive route painted through") => 1,
        Err(s) if s.starts_with("active detail route lower region") => 2,
        Err(s) if s.starts_with("inactive home route remained exposed") => 3,
        Err(s) => panic!("{s}"),
    };
    let wait = (sample.red_ratio() > 0.65) as u64
        + 2 * (sample.blue_ratio() > 0.25) as u64
        + 4 * (sample.teal_ratio() > 0.25) as u64;
    let expected = [
        sample.total as u64,
        sample.red_pixels as u64,
        sample.blue_pixels as u64,
        sample.teal_pixels as u64,
        sample.clean_bg_pixels as u64,
        sample.red_ratio().to_bits(),
        sample.blue_ratio().to_bits(),
        sample.teal_ratio().to_bits(),
        sample.clean_bg_ratio().to_bits(),
        wait,
        verdict,
    ];
    assert_eq!(actual, expected, "{rect:?} {strip} {raw:?} {xml:?}");
}

fn capture(w: u32, h: u32, head: usize) -> Vec<u8> {
    let mut raw = vec![0; head + 4 * (w * h) as usize];
    raw[..4].copy_from_slice(&w.to_le_bytes());
    raw[4..8].copy_from_slice(&h.to_le_bytes());
    raw
}

#[test]
fn limits() {
    let src = include_str!("compare.rs");
    let tail = src
        .split_once("let raw = out.stdout;")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    assert!(tail.len() > 500 && src.matches(tail).count() == 2);
    for n in [0, 1, 2, 14, 15, 16, 24, 25, 26, 64, 65, 66, 84, 85, 86, 100] {
        for rgb in [
            [180, 80, 80],
            [80, 130, 170],
            [60, 110, 100],
            [230, 230, 230],
            [60, 110, 170],
        ] {
            let mut raw = capture(400, 1, 12);
            for (i, p) in raw[12..].chunks_exact_mut(4).enumerate() {
                p[..3].copy_from_slice(if i < 4 * n { &rgb } else { &[0; 3] });
            }
            for xml in [
                "",
                r#"<node resource-id="org.exact.paintprobe:id/home-beacon"/>"#,
                r#"<node text="xINACTIVE HOME BEACON!"/>"#,
            ] {
                apply(raw.clone(), [0, 0, 400, 1], false, xml);
            }
        }
    }
    for len in 0..=32 {
        apply(vec![0; len], [0, 0, 1, 1], false, "")
    }
    for rect in [
        [0, 0, 61, 62],
        [-45, 0, 104, 54],
        [0, 30, 20, 10],
        [0, 0, 0, 0],
        [i32::MIN, i32::MIN, i32::MAX, i32::MAX],
    ] {
        for strip in [true, false] {
            apply(capture(64, 64, 16), rect, strip, "")
        }
    }
    let mut raw = capture(93, 137, 16);
    for (i, p) in raw[16..].chunks_exact_mut(4).enumerate() {
        p.copy_from_slice(&(mix(i as u64) as u32).to_le_bytes());
    }
    for n in 0..=93 {
        for rect in [
            [1, 3, n, 134],
            [0, 2, 90, n],
            [-2, -3, n, 127],
            [2, 5, 103, 137],
        ] {
            for strip in [false, true] {
                apply(raw.clone(), rect, strip, "")
            }
        }
    }
    for i in 0..=255 {
        let mut raw = capture(1, 1, 16);
        raw[0] = i;
        apply(raw, [0, 0, 1, 1], false, "");
    }
}

#[test]
fn generated() {
    for i in 0..count() {
        let x = mix(i);
        let w = (x % 15 + 1) as u32;
        let h = ((x >> 8) % 15 + 1) as u32;
        let head = if x & 256 != 0 { 12 } else { 16 };
        let mut raw = capture(w, h, head);
        for (j, p) in raw[head..].chunks_exact_mut(4).enumerate() {
            let bits = mix(x.wrapping_add(j as u64));
            p.copy_from_slice(&(bits as u32).to_le_bytes());
        }
        let mut rect = [
            -((x >> 18 & 3) as i32),
            -((x >> 20 & 3) as i32),
            w as i32,
            h as i32,
        ];
        match x >> 56 {
            0 => raw.clear(),
            1 => {
                raw.pop();
            }
            2 => raw.push(0),
            3 => rect[0] = rect[2],
            4 => rect[1] = rect[3],
            5 => raw[4] = 0,
            _ => {}
        }
        let xml = xml_case(i, x, PKG);
        apply(raw, rect, x & 0x10000 != 0, &xml);
    }
}
