pub fn ref_score(doc: &Node) -> [u32; 4] {
    let (a, b, c, d) = score(doc);
    [a as u32, b as u32, c as u32, d as u32]
}
pub fn ref_single(doc: &Node) -> Vec<Node> {
    collect_candidates(
        doc,
        Witness {
            id: 0,
            display: Display::Block,
            parent: Display::Block,
            edge: "x",
            change: Change::Delta(1),
        },
    )
}
pub fn guard_checks() {
    use crate::{adapter, check};
    let corpus = crate::ranges::LEGACY;
    let ledger = read_data("development.tsv").unwrap();
    let rules = read_data(RULES).unwrap();
    let frames = read_data("development.frames").unwrap();
    let file = read_data(CLUSTERS).unwrap();
    let key = binding(corpus, &ledger).unwrap();
    check("binding", "reduce_binding", key.clone(), || {
        adapter::binding(&ledger, &REDUCER.concat(), &rules, &frames).unwrap()
    });
    check(
        "verify_clusters",
        "reduce_verify_clusters",
        verify_clusters(corpus, "bad", &ledger),
        || adapter::verify_clusters("bad", &ledger, &key),
    );
    let rows = file.splitn(3, '\n').nth(2).unwrap();
    check("publish", "reduce_publish", file.clone(), || {
        adapter::publish(&key, rows)
    });
    let want = vec![None];
    let read = || Reading::Fragments { node: 0, count: 2 };
    let row = Reduced::measure(Node::default(), want.clone(), &|_| Ok(read()))
        .unwrap()
        .unwrap();
    check(
        "target",
        "reduce_target",
        target_words(row.document.clone(), row.difference),
        || adapter::target(&row.document, row.difference),
    );
    let expected = row.output("").replace('\t', "\n");
    check("reduction", "reduce_row", expected, || {
        adapter::reduction(
            0,
            0,
            "",
            &row.difference.to_string(),
            "",
            &row.document.html(),
            &render_frames(&row.expected),
            &render_frames(&row.actual),
        )
    });
    check(
        "measure",
        "ledger_from_reading",
        Some(row.difference),
        || adapter::measure(&want, read()).map(|r| r.1),
    );
}
