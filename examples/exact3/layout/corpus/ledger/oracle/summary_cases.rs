pub fn summaries() {
    for (id, corpus) in CORPORA.iter().copied().enumerate() {
        for set in Set::BOTH {
            let mut rows = Vec::new();
            let mut data = String::new();
            let mut summary = Summary::default();
            let cases = [
                Outcome::Matched,
                Outcome::Unpublished(2),
                Outcome::Differs(None, 1),
                Outcome::Refused("z".into()),
                Outcome::Trapped("lost".into()),
                Outcome::Refused("a".into()),
                Outcome::Refused("z".into()),
                Outcome::Matched,
            ];
            for (i, (seed, outcome)) in corpus.seeds(set).zip(&cases).enumerate() {
                let doc = generate(seed);
                let family = Family::for_seed(seed);
                let recovered = i == 7 && set == Set::HeldOut;
                let mut reason = "";
                let mut n = 0;
                if recovered {
                    summary.count(seed, family, RECOVERABLE, &doc);
                } else {
                    summary.add(seed, family, outcome, &doc);
                    if let Outcome::Refused(s) = outcome {
                        reason = s;
                    }
                    if let Outcome::Differs(_, total) = outcome {
                        n = *total;
                    }
                }
                let keys = [
                    format!("d{}", i % 4),
                    format!("s{}", i % 3),
                    "t".to_string(),
                ];
                summary.documents.push(keys[0].clone());
                summary.shapes.push(keys[1].clone());
                summary.topologies.push(keys[2].clone());
                let bits = strata(&doc)
                    .into_iter()
                    .enumerate()
                    .fold(0, |s, (i, b)| s | ((b as i32) << i));
                rows.extend([
                    if recovered {
                        5
                    } else {
                        match outcome {
                            Outcome::Matched => 0,
                            Outcome::Unpublished(_) => 1,
                            Outcome::Differs(..) => 2,
                            Outcome::Refused(_) => 3,
                            Outcome::Trapped(_) => 4,
                        }
                    },
                    n as i32,
                    bits,
                ]);
                for key in [&keys[0][..], &keys[1], &keys[2], reason] {
                    rows.push(data.len() as i32);
                    data.push_str(key);
                }
                rows.push(data.len() as i32);
            }
            println!(
                "{}",
                serde_json::json!([
                    "summary",
                    id,
                    set as u32,
                    rows,
                    data,
                    summary.render(corpus, set),
                    summary
                        .assert_admission(corpus, set)
                        .err()
                        .unwrap_or_default()
                ])
            );
        }
    }
}
