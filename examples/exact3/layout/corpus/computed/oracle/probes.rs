pub fn adapter_cases(entry: &str, bypass: bool) {
    use crate::property::Size;
    use crate::{adapter as a, computed as c};
    use exact_layout::{BoxStyle, LayoutUnit};
    let p = Property::Width(Size::Px(9));
    let doc = declared(&p);
    let b = BoxStyle::default();
    let t = TextStyle::default();
    let values = vec![Some("dense".to_owned()); 76];
    let actual = engine_rows(&doc);
    let observed = vec![values.clone(); 2];
    let errors = recorded(&mut Fixture(observed.clone()), "T", &doc);
    let normalized: Vec<_> = observed.iter().map(|v| c::browser(v)).collect();
    let pct = [(29, "29%".to_string())];
    let rule = crate::engine::overflow_directions;
    let mut capture = Captured {
        frames: vec![vec![Some(Frame::default()); 2]; 32],
        documents: vec![],
    };
    let expected = record_direction(&mut capture, rule);
    // Compare each adapter answer with a real Rust answer. Poison one
    // generated binding result, then repeat returning Rust after the call.
    macro_rules! compare {
        ($name:ident,$answer:expr,$original:expr) => {
            if entry.is_empty() || entry == stringify!($name) {
                let stock = $original;
                let returned = $answer;
                let result = if bypass { stock.clone() } else { returned };
                if entry.is_empty() {
                    assert_eq!(result, stock, stringify!($name));
                } else {
                    assert_ne!(result, stock, "bypass {}", entry);
                }
            }
        };
    }
    compare!(names, a::names(), c::names());
    compare!(
        expand,
        a::expand("repeat(2, x)"),
        c::probe_expand("repeat(2, x)")
    );
    compare!(agree, a::agree("x", "x"), c::agree("x", "x"));
    compare!(
        measurement,
        a::measurement(129, false),
        c::probe_border(LayoutUnit::from_raw(129))
    );
    compare!(
        browser_value,
        a::browser_value(&values, 53),
        c::browser(&values)[53].clone()
    );
    compare!(browser, a::browser(&values), c::browser(&values));
    compare!(
        difference,
        a::difference("T", 0, 0, &actual[0][0], &normalized[0][0]),
        errors[0].clone()
    );
    compare!(engine, a::engine(&b, &t), c::engine(&b, &t));
    compare!(row, a::row(0, &b, &t), c::ROWS[0].1(&b, &t));
    compare!(
        percentage,
        a::percentage(29, true).size[0],
        c::binary_fraction_percentage(29).size[0]
    );
    compare!(
        percentage_failures,
        a::percentage_failures(c::binary_fraction_percentage, &pct),
        c::percentage_failures(c::binary_fraction_percentage, &pct)
    );
    compare!(engine_rows, a::engine_rows(&doc), actual.clone());
    compare!(
        compare,
        a::compare("T", &actual, &normalized),
        errors.clone()
    );
    compare!(declared, a::declared(&p), doc.clone());
    compare!(
        control,
        a::control(false, 0, 0, false),
        capture.documents[0].clone()
    );
    compare!(
        direction,
        a::direction(&capture.documents, &capture.frames, rule),
        expected
    );
    compare!(controls, a::controls(), capture.documents.clone());
    let keys = [("width", &p), ("a", &p), ("width", &p)];
    compare!(declarations, a::declarations(&keys), original_index(&keys));
    let mut state = [0u64; 6];
    compare!(session, a::session(&mut state, 0, false, 0), 0);
    compare!(page_properties, a::tree_pages(&doc, 1), actual.clone());
    let mut branched = doc.clone();
    branched
        .children
        .push(Node::default().with(Property::Order(17)));
    compare!(
        page_links,
        a::tree_pages(&branched, 1),
        engine_rows(&branched)
    );
    compare!(wide, a::tree_parts(&doc), actual);
}

pub fn style_cases() -> [usize; 4] {
    use crate::{adapter as a, computed as c};
    use exact_layout::*;
    let mut stats = [0; 4];
    for p in Property::samples() {
        let doc = declared(&p);
        assert_eq!(doc, a::declared(&p));
        if p.has_engine_projection() {
            assert_eq!(a::engine_rows(&doc), engine_rows(&doc), "{p:?}");
            stats[0] += 1;
        }
    }
    for i in 0..2 {
        let dir = [Direction::Ltr, Direction::Rtl][i];
        for e in [-64, -33, -32, -31, -1, 0, 1, 31, 32, 33, 64] {
            for cross in [false, true] {
                assert_eq!(
                    threshold(e, cross, dir),
                    a::control(true, i as u32, e, cross)
                );
                stats[1] += 1;
            }
        }
    }
    for seed in (0..19000).step_by(101).chain([6000, 7002, 12000]) {
        let doc = crate::generate::generate(seed);
        let rows = engine_rows(&doc);
        assert_eq!(a::engine_rows(&doc), rows, "seed {seed}");
        assert_eq!(a::compare("same", &rows, &rows), Vec::<String>::new());
        stats[2] += rows.len();
    }
    for bits in [
        0u32, 0x80000000, 0x7f800000, 0xff800000, 0x7fc04321, 1, 0x80000001, 0x7f7fffff,
    ] {
        let v = f32::from_bits(bits);
        let mut b = BoxStyle::default();
        let mut t = TextStyle::default();
        b.flex_grow = v;
        b.flex_shrink = v;
        b.size = [LengthValue::Percent(v), LengthValue::Px(v)];
        b.grid.columns = vec![GridTrackSize::Fr(v)];
        t.font.size = v;
        t.vertical_align = VerticalAlign::Length(LengthValue::Px(v));
        assert_eq!(a::engine(&b, &t), c::engine(&b, &t), "float {bits:08x}");
        for pair in [(v, 1.0), (1.0, v)] {
            b.aspect_ratio = Some(AspectRatio::new(pair.0, pair.1));
            assert_eq!(
                c::probe_panic(|| a::row(48, &b, &t)),
                c::probe_panic(|| c::ROWS[48].1(&b, &t))
            );
        }
    }
    for p in 0..=u16::MAX {
        for binary in [true, false] {
            let style = if binary {
                c::binary_fraction_percentage(p)
            } else {
                c::written_percentage(p)
            };
            let actual = a::percentage(p, binary).size[0];
            assert_eq!(actual, style.size[0], "{p}");
            if let (LengthValue::Percent(left), LengthValue::Percent(right)) =
                (actual, style.size[0])
            {
                assert_eq!(left.to_bits(), right.to_bits(), "{p}");
            }
            stats[3] += 1;
        }
    }
    let bad = LengthValue::AuthoredPercent("1e-18".parse().unwrap());
    for row in 0..5 {
        let mut b = BoxStyle::default();
        let mut t = TextStyle::default();
        match row {
            0 => b.size[0] = bad,
            1 => b
                .grid
                .columns
                .push(GridTrackSize::MinLength([LengthValue::Auto, bad])),
            2 => t.vertical_align = VerticalAlign::Length(bad),
            3 => {
                b.grid.columns.push(GridTrackSize::Length(bad));
                let other = LengthValue::AuthoredPercent("2e-18".parse().unwrap());
                b.grid_container.auto_repeat[0] = Some(GridAutoRepeat {
                    at: 0,
                    fit: true,
                    tracks: vec![GridTrackSize::Length(other)],
                });
            }
            _ => b.aspect_ratio = Some(AspectRatio::new(f32::NAN, 1.0)),
        }
        assert_eq!(a::row(0, &b, &t), c::ROWS[0].1(&b, &t));
        let stock = c::probe_panic(|| c::engine(&b, &t).join(""));
        assert!(stock.is_err());
        assert_eq!(stock, c::probe_panic(|| a::engine(&b, &t).join("")));
    }
    stats
}

pub fn original_index(keys: &[(&str, &Property)]) -> Vec<usize> {
    let mut map = std::collections::BTreeMap::new();
    for (i, (key, _)) in keys.iter().enumerate() {
        map.insert(*key, i);
    }
    map.into_values().collect()
}

pub fn page_cases() -> usize {
    use crate::{adapter as a, computed as c};
    use exact_layout::*;
    let mut checked = 0;
    let mut check = |equal: bool| {
        assert!(equal, "page case {checked}");
        checked += 1;
    };
    let mut tree = Node::default();
    for i in 0..110 {
        let mut child = Node::default().with(Property::Order(i));
        if i % 2 == 0 {
            child
                .children
                .push(Node::default().with(Property::Order(-i)));
        }
        tree.children.push(child);
    }
    let stock = engine_rows(&tree);
    check(a::engine_rows(&tree) == stock);
    check(a::tree_parts(&tree) == stock);
    for page in [1, 2, 3, 63, 65, 165, 166, 167] {
        check(a::tree_pages(&tree, page) == stock);
    }
    let mut raw = Node::default();
    raw.properties = vec![
        Property::Order(9),
        Property::FontSize(21),
        Property::Order(-2),
    ];
    raw.children.push(Node::default());
    raw.children[0].children.push(Node::default());
    check(a::tree_pages(&raw, 1) == engine_rows(&raw));
    check(a::tree_parts(&raw) == engine_rows(&raw));
    tree.text = "π".repeat(524289);
    check(a::engine_rows(&tree) == engine_rows(&tree));
    let p = Property::Order(1);
    let common = "x".repeat(1048576);
    let mut names: Vec<_> = (0..8300)
        .rev()
        .map(|n| format!("k{:05}", n % 5101))
        .collect();
    names.extend([common.clone(), format!("{common}a"), common.clone()]);
    let entries: Vec<_> = names.iter().map(|s| (s.as_str(), &p)).collect();
    check(a::declarations(&entries) == original_index(&entries));
    let mut b = BoxStyle::default();
    let t = TextStyle::default();
    let pair = GridTrackSize::MinMax(Box::new((GridTrackSize::Auto, GridTrackSize::Fr(2.5))));
    b.grid.columns = vec![pair.clone(); 513];
    b.grid_container.auto_tracks[0] = vec![GridTrackSize::MaxContent; 513];
    for at in [0, 150, 513, usize::MAX] {
        b.grid_container.auto_repeat[0] = Some(GridAutoRepeat {
            at,
            fit: at % 2 == 0,
            tracks: vec![pair.clone()],
        });
        check(a::engine(&b, &t) == c::engine(&b, &t));
        check(a::row(49, &b, &t) == c::ROWS[49].1(&b, &t));
    }
    let value = "repeat(100000, minmax(0, 1fr))";
    check(a::expand(value) == c::probe_expand(value));
    let mut values = vec![None; 76];
    values[49] = Some(value.into());
    check(a::browser(&values) == c::browser(&values));
    values[49] = Some(format!("{common}repeat(3, xy)"));
    values[22] = Some(common.clone());
    values[72] = Some("none".into());
    check(a::browser(&values) == c::browser(&values));
    let long = format!("1.{}1px", "0".repeat(1048576));
    for (x, y) in [
        (&long, "1px"),
        (&common, "z"),
        (&common, common.as_str()),
        (&long, "1"),
    ] {
        check(a::agree(x, y) == c::agree(x, y));
    }
    let expected = format!("page box 0 width: engine {common}, browser other");
    check(a::difference("page", 0, 8, &common, "other") == expected);
    let mut left = vec![vec![String::new(); 72]];
    let mut right = left.clone();
    left[0][8] = common.clone();
    right[0][8] = "other".into();
    check(a::compare("page", &left, &right) == vec![expected]);
    let data = [(29, format!("{common}é"))];
    check(
        a::percentage_failures(c::written_percentage, &data)
            == c::percentage_failures(c::written_percentage, &data),
    );
    checked
}

// Compare K's typed page requests with the original recursive visitor's
// parent/child order. Include repeated and unordered declaration handles.
pub fn document_requests() -> usize {
    use crate::lc as k;
    let mut seed = 0xbfe2f911382c709du64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as u32
    };
    let mut checked = 0;
    for case in 0..1_000_000 {
        let n = 1 + next() as usize % 8;
        let mut counts = [0; 8];
        let mut ends = [0; 8];
        let mut kinds = [0; 24];
        let mut assigned = 1;
        let mut properties = 0;
        let mut children = [0; 8];
        for i in 0..n {
            children[i] = assigned;
            let count = if assigned == i + 1 {
                1 + next() as usize % (n - assigned).max(1)
            } else {
                next() as usize % (n - assigned + 1)
            }
            .min(n - assigned);
            assigned += count;
            counts[i] = count as u32;
            for _ in 0..next() % 4 {
                kinds[properties] = next() % 5;
                properties += 1;
            }
            ends[i] = properties as u32;
        }
        let mut rows = [0; 72];
        let mut links = [0; 7];
        let mut handles = [0; 24];
        let mut bases = [0; 3];
        let size = k::lc_observe_page(
            &counts[..n],
            &ends[..n],
            &kinds[..properties],
            (n - 1) as u32,
            &mut bases,
            &mut rows,
            &mut handles,
        )
        .unwrap();
        assert_eq!(size, (n - 1) as i64, "page {case}");
        let links = &mut links[..n - 1];
        let rows = &mut rows[..9 * n];
        assert_eq!(
            k::lc_observe_page_links(n as u32, rows, links).unwrap(),
            size,
            "links {case}"
        );
        let mut state = [0, u32::MAX, 0, 0];
        let mut request = [0; 4];
        let mut stack = [(0, u32::MAX); 8];
        let mut depth = 1;
        for turn in 0..=2 * n {
            match k::lc_observe_page_step(n as u32, links, rows, &mut state, &mut request).unwrap()
            {
                0 => continue,
                1 => {
                    assert!(depth > 0, "visitor {case} {turn}");
                    depth -= 1;
                    let (id, parent) = stack[depth];
                    let first = if id == 0 { 0 } else { ends[id - 1] };
                    assert_eq!(
                        request,
                        [id as u32, parent, first, ends[id] - first],
                        "visit {case} {turn}"
                    );
                    for j in first..ends[id] {
                        assert_eq!(handles[j as usize], j, "property {case} {j}");
                    }
                    for j in (0..counts[id]).rev() {
                        stack[depth] = (children[id] + j as usize, id as u32);
                        depth += 1;
                    }
                }
                2 => {
                    assert_eq!((depth, state[3]), (0, n as u32), "end {case}");
                    checked += 1;
                    break;
                }
                code => panic!("page {case} turn {turn} status {code}"),
            }
        }
        assert_eq!(checked, case + 1, "unfinished {case}");
    }
    checked
}
