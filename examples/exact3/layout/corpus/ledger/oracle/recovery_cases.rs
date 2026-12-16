pub fn recovered() {
    for id in [0, 1, 2, 6] {
        let c = CORPORA[id];
        let seed = c.seeds(Set::HeldOut).start;
        let doc = generate(seed);
        let key = document_digest(c, &doc);
        let rows = vec![None; doc.count()];
        for (digest, dev) in [
            (frames_digest(c, &key, &rows), rows.clone()),
            (frames_digest(c, "other", &rows), rows.clone()),
            (frames_digest(c, &key, &rows), vec![None; rows.len() + 1]),
        ] {
            let tape = crate::tape(&dev);
            let stored = [
                vec![(c.seeds(Set::Development).start, Expected::Frames(dev))],
                vec![(seed, Expected::Digest(digest.clone()))],
            ];
            println!(
                "{}",
                serde_json::json!([
                    "recover",
                    id,
                    rows.len(),
                    key,
                    digest,
                    tape,
                    recoverable(c, &stored).len()
                ])
            );
        }
    }
}
