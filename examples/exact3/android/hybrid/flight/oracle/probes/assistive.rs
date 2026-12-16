// Appended to a byte-identical copy of the Android test module.
// The original private parsers and verifier are the oracle.
mod k {
    include!("abi/assistive.rs");
}

fn event_oracle(log: &str, api: u32) -> u32 {
    let lines: Vec<_> = log.lines().map(str::to_owned).collect();
    let own = lines
        .iter()
        .filter(|l| filter_pkg_event_line(l, PKG).is_some());
    let mut bits = own.clone().next().is_some() as u32;
    for (i, q) in [
        "Status synced.",
        "Muted note",
        "CONTENT_CHANGE_TYPE_EXPANDED",
        "CONTENT_CHANGE_TYPE_CONTENT_INVALID",
        "CONTENT_CHANGE_TYPE_STATE_DESCRIPTION",
    ]
    .iter()
    .enumerate()
    {
        if has_pkg_content_event(&lines, q) {
            bits |= 2 << i
        }
    }
    let live = own
        .filter(|l| {
            l.contains("EventType: TYPE_WINDOW_CONTENT_CHANGED") && l.contains("Status synced.")
        })
        .count();
    if live == 1
        && bits & 4 == 0
        && required_event_checks(api)
            .iter()
            .all(|(q, _)| has_pkg_content_event(&lines, q))
    {
        bits |= 64
    }
    assert_eq!(
        k::ah_flight_events(log.as_bytes(), api),
        Ok(bits),
        "{api} {log:?}"
    );
    bits
}

fn tree_oracle(xml: &str, stage: u32) -> (Vec<AxNode>, bool) {
    let nodes = parse_uiautomator_xml(xml);
    let (rows, bytes, ok) = read_tree(xml, stage, nodes.len());
    for (n, r) in nodes.iter().zip(rows[14..].chunks_exact(14)) {
        let p = &rows[14 * r[13] as usize..][..14];
        for (row, fields) in [
            (r, [&n.resource_id, &n.class, &n.text, &n.content_desc]),
            (
                p,
                [
                    &n.parent_resource_id,
                    &n.parent_class,
                    &String::new(),
                    &n.parent_content_desc,
                ],
            ),
        ] {
            for (j, s) in fields.iter().enumerate() {
                if j == 2 && std::ptr::eq(row, p) {
                    continue;
                }
                assert_eq!(field(&bytes, row, 2 * j), s.as_bytes(), "{xml:?} field {j}");
            }
        }
        assert_eq!(
            r[8] & 7,
            n.checkable as u32 + 2 * n.checked as u32 + 4 * n.enabled as u32,
            "{xml:?}"
        );
        assert_eq!(bounds(r), n.bounds, "{xml:?}");
    }
    (nodes, ok)
}

fn check_filter<'a>(s: &'a str, pkg: &str) -> Option<&'a str> {
    let yes = event_oracle(s, 36) & 1 != 0;
    assert_eq!(yes, filter_pkg_event_line(s, pkg).is_some());
    yes.then_some(s)
}
fn check_xml(s: &str) -> Vec<AxNode> {
    tree_oracle(s, 0).0
}

#[test]
fn synthetic_journeys() {
    let initial = r#"<node package="P" resource-id="P:id/hdr" text="Accessibility Probe"/>
<node package="P" resource-id="P:id/empty-alert"/>
<node package="P" resource-id="P:id/live-box"><node package="P" text="Live banner"/></node>
<node package="P" class="android.widget.ListView" content-desc="Actions"><node package="P" text="Menu action"/></node>
<node package="P" resource-id="P:id/prog-det" class="android.widget.ProgressBar"/>
<node package="P" resource-id="P:id/chk-agree" class="android.widget.CheckBox" content-desc="Accept terms" checkable="true" enabled="true"/>
<node package="P" resource-id="P:id/sw-mute" class="android.widget.Switch" checkable="true" checked="true"/>"#;
    let agree = r#"<node package="P" resource-id="P:id/chk-agree" checked="true"/>"#;
    let mute = r#"<node package="P" resource-id="P:id/sw-mute"/>"#;
    let update = r#"<node package="P" text="Status synced."/ >"#;
    let cover = r#"<node package="P" resource-id="P:id/cover-label" text="Cover Active"/>"#;
    let log=format!("EventType: TYPE_WINDOW_CONTENT_CHANGED; PackageName: {PKG}; Text: Status synced. CONTENT_CHANGE_TYPE_EXPANDED CONTENT_CHANGE_TYPE_CONTENT_INVALID CONTENT_CHANGE_TYPE_STATE_DESCRIPTION");
    let screens =
        [initial, agree, mute, update, cover].map(|s| s.replace("\"P", "\"org.exact.axprobe"));
    let check = |pages: &[String; 5], events: &str, api: u32| {
        let mut ok = event_oracle(events, api) & 64 != 0;
        let [initial, after_agree, after_mute, after_wave3, after_cover] =
            std::array::from_fn(|i| {
                let (nodes, good) = tree_oracle(&pages[i], i as u32);
                ok &= good;
                nodes
            });
        let j = TreeJourney {
            initial,
            after_agree,
            after_mute,
            after_wave3,
            after_cover,
            wave3_events: events.to_owned(),
            api_level: api,
        };
        let oracle = verify_outside_process_journey(&j);
        assert_eq!(ok, oracle.is_ok(), "{pages:?} {events:?} {oracle:?}");
        ok
    };
    assert!(check(&screens, &log, 36));
    for attr in ["text", "content-desc"] {
        let mut pages = screens.clone();
        pages[0] = pages[0].replace("id/live-box\"", &format!("id/live-box\" {attr}=\"leak\""));
        assert!(!check(&pages, &log, 36));
    }
    tree_oracle(
        &format!(r#"<node package="{PKG}" bounds="[0,0]x1,2]"/>"#),
        0,
    );
    tree_oracle(
        &format!(r#"<node package="{PKG}" bounds="[000000,00]"/>"#),
        0,
    );
    for i in 0..5 {
        let mut pages = screens.clone();
        for (j, ch) in screens[i].char_indices() {
            if !ch.is_alphanumeric() {
                continue;
            }
            pages[i] = screens[i].clone();
            pages[i].replace_range(j..j + 1, "?");
            check(&pages, &log, 36);
        }
    }
    for (i, extra) in [
        (0, "hidden-secret"),
        (0, "hidden-field"),
        (4, "chk-agree"),
        (4, "sw-mute"),
        (4, "open-cover"),
    ] {
        let mut pages = screens.clone();
        pages[i] += &format!(r#"<node package="{PKG}" resource-id="{PKG}:id/{extra}"/>"#);
        assert!(!check(&pages, &log, 36));
    }
    for api in [0, 29, 30, 33, 34, 35, 36, u32::MAX] {
        for (q, _) in required_event_checks(36) {
            check(&screens, &log.replace(q, ""), api);
        }
        assert!(!check(&screens, &format!("{log}\n{log}"), api));
        assert!(!check(&screens, &format!("{log} Muted note"), api));
    }
}

#[test]
fn generated() {
    for space in char::from_u32(0)
        .into_iter()
        .chain((1..=0x3001).filter_map(char::from_u32))
    {
        event_oracle(&format!("EventType: PackageName:{space}{PKG}{space};"), 30);
    }
    tree_oracle(
        &format!(
            "{}<node package=\"{PKG}\" text=\"{}\"/>",
            "<node >".repeat(4096),
            "a".repeat(65536)
        ),
        1,
    );
    for i in 0..count() {
        let x = mix(i);
        let pkg = [PKG, "foreign", "", "org.exact.axprobe.x"][(x % 4) as usize];
        let gap = [" ", "\t", "\u{2007}", "\u{85}", "", " \r ", "x"][(x / 4 % 7) as usize];
        let end = ["Text:", "ContentDescription:", ";", "", "\n"][(x / 28 % 5) as usize];
        let marker = [
            "EventType: TYPE_WINDOW_CONTENT_CHANGED;",
            "EventType:",
            "",
            "Text: EventType:",
        ][(x / 140 % 4) as usize];
        let item = [
            "Status synced.",
            "Muted note",
            "CONTENT_CHANGE_TYPE_EXPANDED",
            "CONTENT_CHANGE_TYPE_CONTENT_INVALID",
            "CONTENT_CHANGE_TYPE_STATE_DESCRIPTION",
            "",
        ][(x / 560 % 6) as usize];
        event_oracle(
            &format!("{i} {marker} PackageName:{gap}{pkg}{gap}{end} {item} PackageName: {PKG};"),
            (x >> 20) as u32 % 40,
        );
        let xml = xml_case(i, x, PKG);
        tree_oracle(&xml, (x % 5) as u32);
    }
}
