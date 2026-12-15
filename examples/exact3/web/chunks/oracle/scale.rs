use policy::{ChunkCapabilities, ImportMap};
use std::collections::BTreeMap;
use std::time::Instant;

fn main() {
    let mut measurements = BTreeMap::new();
    macro_rules! measure {
        ($name:expr, $entry:ident ($($arg:expr),*)) => {{
            let start = Instant::now();
            let expected = policy::$entry($($arg),*);
            let rust = start.elapsed().as_micros();
            let start = Instant::now();
            let actual = adapted::$entry($($arg),*);
            let k = start.elapsed().as_micros();
            assert!(chunks::took(concat!("web_",stringify!($entry))));
            assert!(expected == actual, "mismatch on {}", $name);
            measurements.insert($name.to_string(), [rust,k]);
        }};
    }
    let h = policy::inline_digest(b"shared");
    for n in [20_000, 80_000] {
        let origins = (0..n)
            .rev()
            .map(|i| format!("https://{i:08}.test"))
            .collect::<Vec<_>>();
        let mut words = origins.iter().map(String::as_str).collect::<Vec<_>>();
        words.extend_from_within(..n / 10);
        measure!(
            format!("connect_{n}_plus_10pct_repeated"),
            build_document_csp_with_connect(&[&h], ChunkCapabilities::default(), &words)
        );
    }
    let docs = (0..20_000)
        .rev()
        .map(|i| format!("page{i:08}"))
        .collect::<Vec<_>>();
    let files = docs
        .iter()
        .map(|f| (f.clone(), format!("<script>{f}</script>").into_bytes()))
        .collect();
    measure!(
        "documents_20000",
        policies(&docs, &files, &ImportMap::new(), false, true)
    );
    let html = "a".repeat(8 * 1024 * 1024);
    measure!("sparse_8MiB", inline_scripts(&html));
    for n in [16, 17, 1000] {
        let html = "<script>é</script>".repeat(n);
        measure!(format!("scripts_{n}"), inline_scripts(&html));
    }

    // One whole-row import map keeps parsing cheap. Packing all the rows in
    // a single store would need more than u32::MAX bytes, even without keys.
    let bytes = 1024 * 1024;
    let docs = vec![String::from("a"); 4097];
    let files = BTreeMap::from([(docs[0].clone(), vec![b'x'; bytes])]);
    let map = ImportMap::from([(docs[0].clone(), (0..bytes, h))]);
    assert!(docs.len() * bytes > u32::MAX as usize);
    measure!(
        "documents_4097MiB",
        policies(&docs, &files, &map, true, true)
    );
    let mut docs = docs[..16].to_vec();
    docs.extend(["broken".into(), "missing".into()]);
    let mut files = files;
    files.insert("broken".into(), b"<!--".to_vec());
    measure!(
        "failure_after_page",
        policies(&docs, &files, &map, false, false)
    );
    println!("{}", serde_json::to_string(&measurements).unwrap());
}
