use exact_macos::{build, select};
use std::io::Write;

fn emit_cases(file: &mut std::fs::File) {
    let plan = contract::compile("component App:\n  view:\n    text \"Hello\"\n").unwrap();
    let mut selected = select::select_for_plan(&plan, &MacosAppConfig::defaults_for("hello"), true);
    let mut save = |name: &str, mask: u32, inputs: &[u8], header: &str, swift: &str| {
        writeln!(file, "{name}\t{mask}\t{}\t{}\t{}", hex(inputs), hex(header.as_bytes()), hex(swift.as_bytes())).unwrap();
    };
    for i in 0u32..64 {
        let bit = |b: u32| i & (1u32 << b) != 0;
        selected.worker_engine = bit(0);
        selected.archive_plan.mac_store = bit(1).then(|| "store.rs".into());
        selected.archive_plan.ibex_carrier = bit(2);
        selected.workspace = bit(3);
        selected.archive_plan.app_modules = bit(4);
        let mut names = vec!["discardDraft2".to_owned()];
        if bit(5) {
            names.push("discardDraft".to_owned());
        }
        selected.archive_plan.mac_store_sources = names.clone();
        let mut h = String::new();
        let mut s = String::new();
        calls::emit(&selected, &mut h, &mut s);
        save("calls", i, &pack(&names), &h, &s);
        if i < 8 {
            selected.native_views = bit(1);
            selected.archive_plan.app_modules = bit(2);
            h.clear();
            s.clear();
            native_views::emit(&selected, &mut h, &mut s);
            save("native_views", i, &[], &h, &s);
        }
        if i < 4 {
            selected.webview = bit(1);
            h.clear();
            s.clear();
            reader::emit(&selected, &mut h, &mut s);
            save("reader", i, &[], &h, &s);
            save("updates", i, &[], "", &updates::hooks(bit(0), bit(1)));
        }
    }
    for list in [&[][..], &["apple"], &["a","z0","module9"], &["a","a"], &[""], &["1a"],
                 &["A"], &["abc-"], &["a_"], &["á"], &["b9"], &["a","a0","a"]] {
        let names: Vec<_> = list.iter().map(|v| v.to_string()).collect();
        let valid = launch::validate(&names).is_ok();
        let mut swift = String::new();
        if valid {
            launch::emit(&names, &mut swift);
        }
        save("launch", valid.into(), &pack(&names), "", &swift);
    }
}

fn pack(names: &[String]) -> Vec<u8> {
    let mut buf = Vec::new();
    for name in names {
        buf.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
        buf.extend(name.as_bytes());
    }
    buf
}
