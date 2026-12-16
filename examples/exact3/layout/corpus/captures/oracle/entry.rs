// Compiled only in the differential executable. Each stock branch runs
// against the same Rust types as its forwarded counterpart. A matching
// answer without a completed K call fails the witness.
static LC_HITS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn hit() {
    LC_HITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}
// Observe entry into the stock implementation independently of the ABI
// counter. Only the name being challenged is armed. Other stock functions
// may supply arguments (e.g. the document in sample_drift).
thread_local! {
    static WATCH: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
    static STOCK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
fn original(name: &str) {
    if WATCH.get() == Some(name) {
        STOCK.set(true)
    }
}
fn arm(name: &'static str) {
    LC_HITS.store(0, std::sync::atomic::Ordering::Relaxed);
    STOCK.set(false);
    WATCH.set(Some(name));
}
fn verify_return(name: &str) {
    WATCH.set(None);
    assert!(
        LC_HITS.load(std::sync::atomic::Ordering::Relaxed) > 0,
        "no K result for {name}"
    );
    assert!(!STOCK.get(), "stock fallback for {name}");
}

fn entries(which: &str) {
    let discard = which.starts_with("discard-");
    let which = which.strip_prefix("discard-").unwrap_or(which);
    use std::{fs, path::PathBuf};
    let root = PathBuf::from(std::env::var("LC_CHILD").unwrap());
    let mut reached = Vec::new();
    macro_rules! witness {
        ($entry:literal, $original:expr, $port:expr) => {{
            if which == "all" || which == $entry {
                let expected = $original;
                arm($entry);
                let actual = if which == $entry {
                    if discard {
                        let _ = $port;
                    }
                    $original
                } else {
                    $port
                };
                assert_eq!(expected, actual, "answer {}", $entry);
                verify_return($entry);
                reached.push($entry);
            }
        }};
    }
    let corpus = CORPORA[1];
    let set = Set::Development;
    let manifest = env!("CARGO_MANIFEST_DIR");
    let one = document::Node::default();
    let frames = vec![None];
    let hash = "1234567890abcdef1234567890abcdef";
    witness!(
        "data_path",
        reference::data_path("a/b"),
        adapter::data_path(manifest, "a/b")
    );
    witness!(
        "path",
        reference::path(corpus, set),
        adapter::path(manifest, corpus, set)
    );
    witness!("hex", reference::hex(b"a"), adapter::hex(b"a"));
    witness!(
        "is_digest",
        reference::is_digest(hash),
        lc::lc_captures_is_digest(hash.as_bytes()).unwrap()
    );
    witness!(
        "document_digest",
        reference::document_digest(corpus, &one),
        adapter::document_digest(corpus, &one.browser_html())
    );
    witness!(
        "frames_digest",
        reference::frames_digest(corpus, hash, &frames),
        adapter::frames_digest(corpus, hash, &frames)
    );
    witness!(
        "parse_frames",
        reference::parse_frames(2, ["-"].into_iter()),
        adapter::parse_frames(2, ["-"].into_iter())
    );
    witness!(
        "parse_both",
        reference::parse_both(corpus, "a", "b"),
        adapter::parse_both(corpus, "a", "b")
    );
    witness!(
        "load_both",
        reference::load_both(corpus),
        adapter::load_both(corpus)
    );
    witness!(
        "render",
        reference::render_frames(&frames),
        adapter::render(&frames, false)
    );
    witness!(
        "sample",
        reference::sample(corpus, set, 3),
        adapter::sample(corpus, set, 3)
    );
    witness!(
        "header",
        reference::lc_header(corpus, set, hash),
        adapter::header(corpus, set, hash)
    );
    witness!(
        "generation",
        reference::lc_generation("x", "y"),
        adapter::digest("x", None, "y")
    );
    witness!(
        "sample_drift",
        reference::lc_drift(),
        adapter::sample_drift(
            CORPORA[0],
            set,
            &[(0, Expected::Frames(frames.clone()))],
            vec![(0, frames.clone())]
        )
    );
    let file = root.join("entry.txt");
    witness!(
        "atomic_write",
        reference::atomic_write(&file, "x"),
        adapter::atomic_write(&file, "x")
    );
    witness!("rotation", reference::rotation(), adapter::rotation());
    // Refuse the greeting. Both record and validate must stop before any
    // file operation. The scripted child exits without measuring a page.
    fs::write(root.join("mode"), "startup").unwrap();
    witness!("record", reference::record(corpus), adapter::record(corpus));
    witness!(
        "validate_sample",
        reference::validate_sample(0),
        adapter::validate_sample(0)
    );
    witness!(
        "start",
        browser::Browser::start().err(),
        port_browser::Browser::start().err()
    );
    witness!(
        "start_for",
        browser::Browser::start_for(corpus).err(),
        port_browser::Browser::start_for(corpus).err()
    );
    let value = serde_json::json!([1, 2, 3, 4, 5, 6]);
    witness!("frame", browser::frame(&value), port_browser::frame(&value));
    fs::write(root.join("mode"), "[[null]]").unwrap();
    let mut stock = browser::Browser::start().unwrap();
    let mut port = port_browser::Browser::start().unwrap();
    let props = serde_json::json!({"properties":[["color","red"]]});
    witness!(
        "request",
        stock.lc_request(props.clone()),
        port.request(props.clone())
    );
    witness!("capture", stock.capture(&[&one]), port.capture(&[&one]));
    witness!(
        "capture_percent_calc",
        stock.capture_percent_calc(&[&one]),
        port.capture_percent_calc(&[&one])
    );
    witness!(
        "capture_candidates",
        stock.capture_candidates(&[&one]),
        port.capture_candidates(&[&one])
    );
    witness!(
        "computed",
        stock.computed(&[&one], &["width"]),
        port.computed(&[&one], &["width"])
    );
    if which == "drop" || which == "all" {
        drop(stock);
        let another = browser::Browser::start().unwrap();
        arm("drop");
        if which == "drop" {
            if discard {
                drop(port);
            }
            drop(another)
        } else {
            drop(port)
        }
        verify_return("drop");
        reached.push("drop");
    }
    println!("{}", serde_json::json!(reached));
}
