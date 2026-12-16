use crate::{
    captures::Expected,
    document::Node,
    engine::Reading,
    ledger::Outcome,
    ranges::{CORPORA, Set},
};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
thread_local! {static FAULT:Cell<&'static str>=Cell::new("");}
fn changed(symbol: &str) -> bool {
    FAULT.get() == symbol
}

// Compare genuine answers first. Then disturb one ABI output *after*
// the K call. A forwarder returning a Rust answer after calling K
// would mask the disturbance. Inject that bypass separately per entry.
thread_local! {
    static ORIGINAL: std::cell::RefCell<Option<Box<dyn std::any::Any>>> = std::cell::RefCell::new(None);
}
fn bypass(name: &str) -> bool {
    !FAULT.get().is_empty() && std::env::args().nth(1).as_deref() == Some(name)
}
fn original<T: 'static>() -> T {
    ORIGINAL.with(|o| *o.take().unwrap().downcast::<T>().unwrap())
}
fn check<T: std::fmt::Debug + PartialEq + Clone + 'static>(
    entry: &str,
    symbol: &'static str,
    reference: T,
    call: impl Fn() -> T,
) {
    if let Some(selected) = std::env::args().nth(1) {
        if entry != selected {
            return;
        }
    }
    assert_eq!(call(), reference, "reference {entry}");
    ORIGINAL.with(|o| o.replace(Some(Box::new(reference.clone()))));
    FAULT.set(symbol);
    let observed = call();
    FAULT.set("");
    assert_ne!(observed, reference, "bypassed {entry}");
    println!("{entry}");
}
fn main() {
    let doc = Node::default();
    let bits = ledger::strata(&doc)
        .into_iter()
        .enumerate()
        .fold(0, |bits, (i, x)| bits | ((x as u32) << i));
    let kinds = ledger::shape(&doc, true);
    let topology = ledger::shape(&doc, false);
    let split = 1 + kinds.len() as u32;
    let end = split + topology.len() as u32;
    check(
        "observe",
        "ledger_observe",
        (
            [0, 0, bits, 0, 1, split, end, end],
            format!("d{kinds}{topology}").into_bytes(),
        ),
        || adapter::observe(&doc, "d", Some(&Outcome::Matched), 0),
    );
    let why = ledger::observed("a", "b").unwrap();
    check("notice", "ledger_notice", why.len(), || {
        adapter::notice(3, Set::Development, Some(&why), &mut [0; 4], &mut vec![])
    });
    let lines = "#comment\n1\ta\tb";
    let tail = lines.lines().find(|line| !line.starts_with('#')).unwrap();
    check(
        "line",
        "representatives_next",
        Some([lines.len() - tail.len(), lines.len(), lines.len()]),
        || adapter::line(lines, 0),
    );
    check(
        "seed_number",
        "representatives_seed",
        "42".parse::<u64>().map_err(|_| "bad seed".to_owned()),
        || adapter::seed_number("42"),
    );
    let frames = vec![None, None];
    check(
        "frame_text",
        "representatives_frames",
        captures::render_frames(&frames).replace('\t', " "),
        || adapter::frame_text(&frames),
    );
    let seeds = BTreeSet::from([1, 2, 7]);
    let empty = BTreeSet::new();
    let c = CORPORA[1];
    let set = Set::Development;
    let input = "# seed\tfamily\toutcome\tfirst difference or diagnostic\n6000\tx\tmatched\n";
    check(
        "floor_error",
        "ledger_floor_error",
        ledger::matched(c, set, "").unwrap_err(),
        || adapter::floor_error(1, set, 1, ""),
    );
    let error = std::io::Error::from(std::io::ErrorKind::NotFound);
    check(
        "io_message",
        "ledger_io",
        format!("open data: {error}"),
        || adapter::io_message(8, 0, "data", &error.to_string()),
    );
    let refused = Reading::Refused("bad".to_owned());
    check(
        "rejected",
        "ledger_rejected",
        format!("the engine now reads {refused:?}"),
        || adapter::rejected(3, "bad"),
    );
    let argv = vec![String::from("check")];
    let line = "1\ta\tb\tc\td\te\tf\tg";
    check("shape", "shape_key", ledger::shape(&doc, false), || {
        adapter::shape(&doc, 0, None)
    });
    check(
        "difference",
        "ledger_difference",
        ledger::observed("a", "b"),
        || adapter::difference("a", "b"),
    );
    check(
        "runs",
        "ledger_write_seed_runs",
        ledger::runs(&seeds),
        || adapter::runs(&seeds),
    );
    check(
        "check_floor",
        "ledger_check_floor",
        ledger::floor(set, &seeds, &empty, false),
        || {
            adapter::check_floor(set, &[1, 2, 7], &[], false)
                .err()
                .unwrap_or_default()
        },
    );
    check("plan", "main_run", plan(&argv, true), || {
        adapter::plan(&argv, true)
    });
    check(
        "fields",
        "representatives_fields",
        representatives::fields(line),
        || adapter::fields(line),
    );
    check(
        "verdict",
        "representatives_verify",
        representatives::verdict("ok", "bad", "d", None, "a", "a"),
        || adapter::verdict("ok", "bad", "d", None, "a", "a"),
    );
    check(
        "matched",
        "ledger_matched_seeds",
        ledger::matched(c, set, input).map(|ids| ids.into_iter().collect::<Vec<_>>()),
        || adapter::matched(c, set, input),
    );
    let mut flags = [0; 500];
    flags[0] = 1;
    check(
        "members",
        "ledger_members",
        ledger::matched(c, set, input)
            .unwrap()
            .into_iter()
            .collect::<Vec<_>>(),
        || adapter::members(1, set, &flags),
    );
    check("strata", "ledger_strata", ledger::strata(&doc), || {
        adapter::strata(&doc)
    });
    let out = Outcome::Matched;
    check("row", "ledger_row", ledger::ref_row(&out), || {
        adapter::row(&out)
    });
    check("index", "ledger_index", ledger::ref_index(&out), || {
        adapter::index(&out)
    });
    let expected = Expected::Frames(vec![None]);
    let reading = || Reading::Frames(vec![None]);
    check(
        "score",
        "ledger_from_reading",
        Outcome::from_reading(c, "", &expected, reading()),
        || adapter::score(c, "", &expected, reading(), false, None).unwrap(),
    );
    let html = doc.html();
    let table = adapter::Declarations {
        keys: vec![],
        ends: vec![],
        values: vec![],
        extra: vec![],
    };
    check(
        "parse",
        "representatives_parse",
        representatives::spelling(&html),
        || adapter::parse(&html, &BTreeMap::new()),
    );
    check(
        "parse_table",
        "representatives_parse",
        representatives::spelling(&html),
        || adapter::parse_table(&html, &table),
    );
    check(
        "declarations",
        "representatives_declarations",
        representatives::first(c),
        || adapter::declarations(c).keys[0],
    );
    let p = property::Property::Width(property::Size::Px(4));
    check(
        "simpler",
        "property_simpler",
        p.simpler().len() as u32,
        || adapter::simpler(&p),
    );
    check(
        "score_tree",
        "reduce_assess",
        reduce::ref_score(&doc),
        || adapter::score_tree(&doc),
    );
    let mut node = doc.clone();
    node.text = "X".into();
    check(
        "candidates",
        "reduce_order",
        reduce::ref_single(&node),
        || adapter::candidates(&node, &[0], &[0, 2, 2]),
    );
    let seed = c.seeds(Set::HeldOut).start;
    let document = generate::generate(seed);
    let frames = vec![None; document.count()];
    let key = captures::document_digest(c, &document);
    let digest = captures::frames_digest(c, &key, &frames);
    let stored = [
        vec![(6000, Expected::Frames(frames))],
        vec![(seed, Expected::Digest(digest))],
    ];
    check(
        "recoverable",
        "ledger_recoverable",
        ledger::recoverable(c, &stored),
        || adapter::recoverable(c, &stored),
    );
    reduce::guard_checks();
}
