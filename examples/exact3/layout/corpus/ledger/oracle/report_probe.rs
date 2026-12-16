pub fn outputs() -> usize {
    let rules = read_data(RULES).unwrap();
    let mut n = 0;
    for &corpus in crate::ranges::CORPORA {
        let file = read_data(&corpus.file(CLUSTERS)).unwrap();
        let ledger = read_data(&corpus.file("development.tsv")).unwrap();
        let mut rows = String::new();
        for row in file.lines().skip(2) {
            let fields: Vec<_> = row.split('\t').collect();
            let [count, shape, seed, d, _, html, chrome, actual] = fields[..] else {
                unreachable!()
            };
            rows.push_str(&crate::adapter::reduction(
                count.parse().unwrap(),
                seed.parse().unwrap(),
                shape,
                d,
                &rules,
                html,
                chrome,
                actual,
            ));
            n += 1;
        }
        let key = binding(corpus, &ledger).unwrap();
        assert_eq!(crate::adapter::publish(&key, &rows), file);
    }
    n
}
