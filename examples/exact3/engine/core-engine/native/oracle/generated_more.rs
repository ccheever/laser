// Included in ce_generated next to the pinned Rust functions.
use exact_core::scene_delta::columns::{ce_input, ce_string};

fn transfer_case(
    i: usize,
    wire: &str,
    kind: &str,
    event: EventKind,
    token: &str,
    raw: u64,
    plan: &exact_core_plan::PlanRef,
) {
    let id = exact_route::encode_uri_component(wire.splitn(6, '\n').nth(5).unwrap_or(""));
    let deny = match i % 7 {
        0 => id,
        1 => format!("other\n{id}\n"),
        2 => token.into(),
        3 => "\n".into(),
        _ => String::new(),
    };
    let accepted = if i % 5 == 1 { "x-exact/other" } else { kind };
    let mut cols = vec![];
    if i % 5 != 0 {
        cols.push((PropId::DropAccept as u16, ce_string(accepted)));
    }
    if i % 7 != 4 {
        cols.push((
            PropId::DropReject as u16,
            if i % 7 == 5 {
                Value::Int(2)
            } else {
                ce_string(&deny)
            },
        ));
    }
    let props = ce_input(cols);
    let expected = local_drop(&props, wire, event);
    assert_eq!(
        adapter::local_drop(&props, wire, event),
        expected,
        "drop {i} {wire:?} {accepted:?} {deny:?}"
    );
    let mut rust = Sides::default();
    let mut actual = Sides::default();
    let preview = if i % 2 == 0 {
        [raw as u32, i as u32, 1]
    } else {
        [0; 3]
    };
    publish_drop(1, &props, &mut rust, preview);
    adapter::publish_drop(1, &props, &mut actual, preview);
    assert_eq!(
        actual.drop_targets, rust.drop_targets,
        "publish drop {i} {accepted:?} {deny:?}"
    );
    let mut cols = vec![
        (PropId::Draggable as u16, Value::Bool(i % 17 != 0)),
        (PropId::LiftInset as u16, Value::Int(raw as i64)),
        (PropId::LiftRadius as u16, Value::Float(raw)),
        (
            PropId::LiftBackground as u16,
            ce_string(
                [
                    "transparent",
                    "-exact-background",
                    "-exact-grouped-background",
                    "-exact-secondary-grouped-background",
                    "-exact-tertiary-grouped-background",
                    token,
                ][i % 6],
            ),
        ),
    ];
    for (bit, (key, value)) in [
        (PropId::TransferText, token),
        (PropId::TransferHtml, wire),
        (PropId::TransferType, kind),
        (PropId::TransferData, &deny),
        (PropId::TransferFiles, "a\r\nb\n"),
        (PropId::TransferPictures, token),
        (
            PropId::TransferNames,
            if i % 3 == 0 { "a\nb" } else { token },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        if raw & (1 << bit) != 0 {
            cols.push((key as u16, ce_string(value)));
        }
    }
    let props = ce_input(cols);
    let site = Site {
        declaration: if i % 2 == 0 {
            exact_core_plan::lists::VIEW
        } else {
            0
        },
        ..Site::default()
    };
    let result = publish_drag_offer(1, &props, &mut rust, plan, site);
    assert_eq!(
        adapter::publish_drag_offer(1, &props, &mut actual, plan, site),
        result,
        "drag {i} {raw:x} {wire:?} {token:?}"
    );
    assert_eq!(
        actual.drag_offers, rust.drag_offers,
        "offer {i} {raw:x} {wire:?} {token:?}"
    );
}

fn scalar_case(i: usize, raw: u64, title: &str, symbol: &str, label: &str) {
    let value = if i % 16 == 0 {
        (1u64 << (25 + i / 16 % 39)) - 1
    } else {
        raw
    };
    assert_eq!(
        k::ce_native_pixel(2, value).unwrap(),
        (value as i64 as f32).to_bits(),
        "i64 {i} {value:x}"
    );
    let f = f64::from_bits(raw) as f32;
    let got = k::ce_native_pixel(3, raw).unwrap();
    assert!(
        if f.is_nan() {
            f32::from_bits(got).is_nan()
        } else {
            got == f.to_bits()
        },
        "f64 {i} {raw:x}"
    );
    let spec = encode_chrome_spec(title, symbol, label);
    assert_eq!(spec, encode_tab_spec(title, symbol, label));
    let mut bytes = vec![0; spec.len()];
    let n = k::ce_native_spec(
        title.as_bytes(),
        symbol.as_bytes(),
        label.as_bytes(),
        &mut bytes,
    )
    .unwrap();
    assert_eq!(n as usize, spec.len(), "spec {i} {spec:?}");
    assert_eq!(bytes, spec.as_bytes(), "spec {i} {spec:?}");
    let mut p = packet::Packet::new(Default::default());
    let h = p.text(title);
    let n = k::ce_native_collapse(&p.pool, h, 0, &mut bytes).unwrap();
    assert_eq!(
        &bytes[..n as usize],
        exact_text::whitespace::collapse_normal(title).as_bytes(),
        "collapse {i} {title:?}"
    );
    use exact_core_plan::paint::{PaintInputs, ScopeColor};
    let colors = [
        None,
        Some(ScopeColor::Inherit),
        Some(ScopeColor::Auto),
        Some(ScopeColor::Pair([raw as u32, (raw >> 32) as u32])),
    ];
    let paint = PaintInputs {
        color_scheme: [None, Some(0), Some(1), Some(2), Some(3)][i % 5],
        accent_color: colors[i / 5 % 4],
        caret_color: colors[i / 20 % 4],
        ..Default::default()
    };
    let input = (i % 101 != 0).then_some(&paint);
    let mut rust = Sides::default();
    let mut actual = Sides::default();
    record_colour_scope(&mut rust, 1, input);
    adapter::record_colour_scope(&mut actual, 1, input);
    assert_eq!(actual.scopes, rust.scopes, "scope {i} {raw:x}");
}

fn field_case(i: usize, text: &str) {
    let mut p = packet::Packet::new(Default::default());
    let mut a = [0; 20];
    a[1] = 4;
    a[9] = 1;
    let ty = ["password", "EMAIL", "url", "text", "search"][i % 5];
    a[2] = p.text(ty);
    let mut b = [0; 16];
    assert_eq!(k::ce_native_field(&a, &p.pool, &mut b).unwrap(), 0);
    assert_eq!(b[4], [11, 37, 0, 0, 0][i % 5], "field type {ty}");
    a[2] = 0;
    a[11 + i % 4] = p.text(text);
    let lower = text.to_ascii_lowercase();
    let expected = match i % 4 {
        0 => exact_scene::field_capitalization(&lower).map(|_| ()),
        1 => exact_scene::field_keyboard(&lower).map(|_| ()),
        2 => exact_scene::field_returnkey(&lower).map(|_| ()),
        _ => autocomplete(text).map(|_| ()),
    };
    let status = k::ce_native_field(&a, &p.pool, &mut b).unwrap();
    assert_eq!(
        adapter::field_result(status, &p, &a, &b),
        expected,
        "field refusal {i} {text:?}"
    );
}

pub(crate) fn navigation_case(
    i: usize,
    reader: &ReaderProjection,
    numbers: &NodeNumbers,
    [root, a, b]: [u32; 3],
    raw: u64,
    text: &str,
) {
    let mut nav = Navigation::default();
    let name = format!("id-{raw}");
    let route = NavRoute {
        node: root,
        key: Some(raw),
        back: None,
        mode: (i % 3) as u32,
        scroll_selector: (i % 4 != 3).then(|| name.clone()),
    };
    for node in [root, a, b] {
        let is_root = node == root;
        nav.apply(
            node,
            NavUpdate {
                facts: 0,
                children: Some(if is_root { vec![a, b] } else { vec![] }),
                name: (node == a || (i % 4 == 0 && node == b)).then(|| name.clone()),
                scrolls: i % 4 == 2,
                disabled: false,
                symbol: None,
                route: is_root.then(|| route.clone()),
            },
        );
    }
    let pushed = BTreeSet::from([if raw & 16 == 0 {
        raw
    } else {
        raw.rotate_left(32)
    }]);
    let mut rust = Sides::default();
    let mut actual = Sides::default();
    let expected = nav.publish(reader, numbers, &mut rust, &pushed);
    assert_eq!(
        expected.is_err(),
        i % 4 < 2,
        "nav {i} {name:?} {expected:?}"
    );
    assert_eq!(
        nav.generated_nav(reader, numbers, &mut actual, &pushed),
        expected,
        "nav {i} {text:?} {name:?}"
    );
    assert_eq!(actual.chrome, rust.chrome, "chrome {i} {name:?}");
    assert_eq!(actual.chrome_items, rust.chrome_items, "items {i} {name:?}");
    assert_eq!(actual.covered, rust.covered, "covered {i} {name:?}");
}
