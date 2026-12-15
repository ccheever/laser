include!("flags.rs");
#[allow(unused_imports)]
pub(crate) mod k {
    include!("abi/mac.rs");
}

fn compare_links(s: &select::SelectedPlan, record: bool, i: usize) {
    let bits = flags(s);
    let weights = &s.worker_font_weights;
    let names = pack(&s.launch);
    let sources = pack(&s.archive_plan.mac_store_sources);
    let ibex = s.archive_plan.ibex_carrier;
    let (h, swift) = exact_macos::links::emit_links(s);
    for (header, expected) in [(true, h), (false, swift)] {
        let render = |buf: &mut [u8]| k::mac_links(header, &bits, weights, &names, &sources,
                                                    false, ibex, buf).unwrap();
        let need = render(&mut []);
        let mut buf = vec![0; need as usize];
        assert_eq!(render(&mut buf), need);
        if expected.as_bytes() != buf {
            let at = expected.as_bytes().iter().zip(&buf).position(|(a,b)| a!=b)
                .unwrap_or(expected.len().min(buf.len()));
            std::fs::write("rust-output", &expected).unwrap();
            std::fs::write("k-output", &buf).unwrap();
            panic!("links {i}, header {header}, byte {at}, Rust {} K {}",expected.len(),buf.len());
        }
        let mut file = std::fs::OpenOptions::new().create(true).append(true).open("links.tsv").unwrap();
        let weight_bytes = weights.iter().flat_map(|w|w.to_le_bytes()).collect::<Vec<_>>();
        let digest = buf.iter().fold(0xcbf29ce484222325u64, |v,b| (v ^ u64::from(*b)).wrapping_mul(0x100000001b3));
        writeln!(file,"{header}\t{}\t{}\t{}\t{}\t{ibex}\t{need}\t{digest}",hex(&bits),hex(&weight_bytes),hex(&names),hex(&sources)).unwrap();
        if record {
            let tag = if header { "h" } else { "swift" };
            std::fs::write(format!("case{i}.{tag}"), expected).unwrap();
            std::fs::write(format!("case{i}.bits"), &bits).unwrap();
            std::fs::write(format!("case{i}.weights"), weights.iter().flat_map(|w|w.to_le_bytes()).collect::<Vec<_>>()).unwrap();
        }
    }
}

fn links() {
    let plan = contract::compile("component App:\n  view:\n    text \"Hello\"\n").unwrap();
    let config = MacosAppConfig::defaults_for("hello");
    let mut s = select::select_for_plan(&plan, &config, true);
    compare_links(&s, true, 0);
    let mut state = 1252u32;
    for i in 1..=256 {
        let mut bit = || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            i == 1 || (i != 2 && state >> 31 != 0)
        };
        include!("vary.rs");
        s.archive_plan.tier2 = bit();
        s.archive_plan.images = bit();
        s.archive_plan.development = bit();
        s.archive_plan.clipboard_writer = bit();
        s.archive_plan.app_modules = bit();
        s.archive_plan.mac_store = bit().then(|| "store.rs".into());
        s.archive_plan.ibex_carrier = bit();
        s.archive_plan.piece = if bit() {"inputs"} else {"session"}.into();
        let captured = exact_apple_tool::build::CapturedInputs {clock:bit(),shown:bit()};
        s.captured = bit().then_some(captured);
        s.worker_font_weights = match i%4 {
            0 => vec![],
            1 => vec![400,700],
            2 => vec![100,u32::MAX],
            _ => vec![0,456,500,600],
        };
        if i > 2 {
            s.launch = if bit() {vec!["abc1".into(),"second".into()]} else {vec![]};
            s.archive_plan.mac_store_sources = if bit() {vec!["discardDraft".into()]} else {vec![]};
        }
        compare_links(&s, i==1, i);
    }
    let rows = std::fs::read_to_string("links.tsv").unwrap();
    let count = rows.lines().count();
    assert_eq!(count % 2, 0);
    std::fs::write("link_count", (count / 2).to_string()).unwrap();
}
