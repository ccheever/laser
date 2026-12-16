// One independent return-value challenge per linked entry. Each faulty
// variant still executes K. The caller sees the Rust answer instead.
// A second invocation flips the low bit at the K return boundary.
#![allow(dead_code, unused_imports)]
include!("position_inputs.rs");
include!("messages.rs");
mod output {
    include!("stock_output.rs");
}
fn decision(op: &str, bits: &str, sheet: &str) -> i32 {
    include_str!("shape.tsv")
        .lines()
        .map(|s| s.split('\t').collect::<Vec<_>>())
        .find(|r| r[..3] == [op, bits, sheet])
        .unwrap()[3]
        .parse()
        .unwrap()
}

fn check(challenge: bool) {
    use design::*;
    macro_rules! entry {
        ($name:literal,$call:expr,$rust:expr) => {{
            let expected = $rust;
            let wire = $call.unwrap();
            let returned = if option_env!("DESIGN_SUBSTITUTE") == Some($name) {
                expected
            } else {
                wire
            };
            assert_eq!(
                returned,
                if challenge { !expected } else { expected },
                "discarded K result at {}",
                $name
            );
            if !challenge {
                println!("{}", $name);
            }
        }};
    }
    let mut buf = [0u8; 512];
    entry!(
        "web_design_payload",
        web_design_payload(0, b"x", &[], &mut [], &mut [], &mut buf),
        3
    );
    assert_eq!(&buf[..3], b"\"x\"");
    entry!(
        "web_design_event",
        web_design_event(b"[]", &mut [0; 135], &mut buf),
        1
    );
    let js = retained(false);
    entry!(
        "web_design_retained",
        web_design_retained(0, &mut buf),
        js.len() as i64
    );
    assert_eq!(&buf[..js.len()], js.as_bytes());
    let original = r#"{"inputs_sha256":"x","sites":[],"styles":{}}"#;
    entry!(
        "web_design_table",
        web_design_table(b"{}", b"[]", b"\"x\"", b"", b"", &mut buf),
        original.len() as i64
    );
    assert_eq!(&buf[..original.len()], original.as_bytes());
    let dial = exact_forma::Dial {
        kind: exact_forma::DialKind::Length,
        value: exact_forma::At {
            line: 2,
            col: 0,
            value: "\n4px".into(),
        },
        range: None,
        meta: vec![],
    };
    let src = "µ\n4px\n";
    let spec = exact_session_host::DialRange {
        bounds: "0px..24px".into(),
        step: None,
    };
    let value = with_dial_range(src, "scale", Some(&dial), "4px", &spec).unwrap();
    entry!(
        "web_design_range_mode",
        web_design_range_mode(
            src.as_bytes(),
            b"\n4px",
            b"4px",
            spec.bounds.as_bytes(),
            b"",
            b"",
            b"",
            b"",
            1,
            0,
            2,
            0,
            true,
            &mut buf
        ),
        value.len() as i64
    );
    assert_eq!(&buf[..value.len()], value.as_bytes());
    let refusal = with_dial_range(src, "scale", None, "4px", &spec).unwrap_err();
    entry!(
        "web_design_error",
        web_design_error(1, -10, 0, b"scale", &mut buf),
        refusal.len() as i64
    );
    assert_eq!(&buf[..refusal.len()], refusal.as_bytes());
    entry!(
        "web_design_pair_color",
        web_design_pair_color(1, false),
        decision("3", "1", "0") as u32
    );
    entry!(
        "web_design_prepare_token_edit",
        web_design_prepare_token_edit(1, 0, false, false, false),
        decision("1", "1", "0")
    );
    entry!(
        "web_design_prepare_source",
        web_design_prepare_source(0, 1, false),
        decision("0", "0", "1")
    );
    entry!(
        "web_design_sheet_change",
        web_design_sheet_change(1, true, false),
        decision("0", "0", "1") as u32
    );
    entry!(
        "web_design_shift",
        web_design_shift(true, true, false, false, true, true, false, false),
        true
    );
    let mut slots = [0; 7];
    entry!(
        "web_design_transition",
        web_design_transition(5, 0, 0, 1, 1, 3, &mut slots),
        0
    );
    assert_eq!(slots, [3, 1, 1, 1, 3, 3, 2]);
    let imports = BTreeMap::from([("k", "v")]);
    let loan = [2, 2];
    entry!(
        "web_design_source_at",
        web_design_source_at(1, 1, 2, &loan),
        if imports.contains_key("k") { 2 } else { 0 }
    );
    entry!(
        "web_design_overlays",
        web_design_overlays(1, 1, &loan, 0, 0, &mut slots),
        2 + 2 * imports.len() as i64
    );
    assert_eq!(&slots[..4], &[1, 1, 2, 2]);
    entry!(
        "web_design_graph_import",
        web_design_graph_import(false, true, true),
        Path::new("k.contract").extension().unwrap() == "contract"
    );
    entry!(
        "web_design_selection",
        web_design_selection(true, true, false),
        3
    );
    entry!(
        "web_design_check_imports",
        web_design_check_imports(true, true, b"v", b"x"),
        imports["k"] == "x"
    );
    let mut actual = design_imports::host::Session::new(1).unwrap();
    actual.create(0).unwrap();
    entry!(
        "imports.put",
        actual.put(0, b"", b"k", b"v", false, &mut buf),
        ("k".len() + imports["k"].len()) as i64
    );
    entry!(
        "imports.find",
        actual.find(0, &buf, b"e", b"k"),
        imports.keys().position(|k| *k == "k").unwrap() as i64
    );
    entry!("imports.count", actual.count(0), imports.len() as u32);
    entry!(
        "imports.row",
        actual.row(0, 0, &mut slots),
        !imports.is_empty()
    );
    assert_eq!(&slots[..3], &[0, 1, 2]);
    let mut rust = EditScripts::default();
    rust.route("a", ["b", "", "", "", ""], None);
    let mut next = rust.against();
    next.route("a", ["b", "", "", "", ""], None);
    let matches = rust.matches(&next);
    let (count, bytes, _) = rust.work();
    let mut out = [0u64; 8];
    let row = [1, 1, 0, 0, 0, 0, 0];
    entry!(
        "web_design_scripts",
        web_design_scripts(b"ab", &row, 1, 0, 1, &mut out),
        0
    );
    assert_eq!((out[0], out[1]), (count as u64, bytes as u64));
    entry!(
        "web_design_lookup",
        web_design_lookup(b"ab", &row, b"ab", &row, &mut out),
        0
    );
    assert_eq!(&out[..2], &[matches as u64, bytes as u64]);
    let mut totals = [0u64; 3];
    let mut seen = [0; 1];
    entry!(
        "web_design_verdict",
        web_design_verdict(b"a", 1, 1, &mut buf, &mut slots, &mut seen, &mut totals),
        0
    );
    assert_eq!(totals, [count as u64, 1, bytes as u64]);
    entry!(
        "web_design_agrees",
        web_design_agrees(true, 1, &seen),
        matches
    );
    let mut log = design_storage::host::Session::new(2).unwrap();
    log.create(0).unwrap();
    log.create(1).unwrap();
    entry!("storage.store", log.store(0, b"ab", &row), 0);
    entry!("storage.count", log.count(0), count as u32);
    entry!("storage.work", log.work(0), bytes as u64);
    entry!(
        "storage.compare",
        log.compare(0, b"ab", &row),
        2 * bytes as i64 + matches as i64
    );
    entry!("storage.mark", log.mark(1, b"a", 1, 1), 0);
    entry!("storage.agrees", log.agrees(1, true, 1), matches);
    let mut fields = [0; 8];
    entry!(
        "storage.copy_row",
        log.copy_row(0, 0, &mut buf, &mut fields),
        1 + bytes as i64
    );
    assert_eq!(&buf[..2], b"ab");
    let mut styles = design_styles::host::Session::new(2).unwrap();
    styles.create(0).unwrap();
    styles.create(1).unwrap();
    let sheets = BTreeMap::from([("a", "b")]);
    entry!(
        "styles.add",
        styles.add(0, 128, b"a", b"b"),
        sheets.contains_key("a")
    );
    let mut data = [0; 3];
    let mut meta = [0; 2];
    entry!(
        "styles.size",
        styles.size(0),
        (3u64 << 32) + sheets.len() as u64
    );
    entry!("styles.dump", styles.dump(0, &mut data, &mut meta), true);
    assert_eq!(data, [128, b'a', b'b']);
    entry!(
        "styles.assess",
        styles.assess(0, &data, &meta, true, false, false),
        decision("0", "0", "0")
    );
    entry!(
        "styles.fork",
        styles.fork(1, &data, &meta, b"light"),
        decision("3", "1", "0")
    );
    let document = output::document_sheet(sheets["a"]);
    entry!(
        "styles.document",
        styles.document(0, &mut buf),
        document.len() as i64
    );
    assert_eq!(&buf[..document.len()], document.as_bytes());
}
fn main() {
    check(std::env::var_os("DESIGN_CHALLENGE").is_some());
}
