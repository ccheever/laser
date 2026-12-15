mod kw {
    include!(env!("ADAPTER"));
}
mod lowered {
    pub struct Delivery {
        pub messages: String,
    }
    pub struct Worlds {
        pub bundles: std::collections::BTreeMap<String, Delivery>,
    }
    pub struct Facts {
        pub worlds: Worlds,
    }
    pub struct Plan {
        pub facts: Facts,
        pub plan: exact_plan::Plan,
    }
    impl std::ops::Deref for Plan {
        type Target = exact_plan::Plan;
        fn deref(&self) -> &Self::Target {
            &self.plan
        }
    }
    pub mod adapter {
        include!(env!("SEND"));
    }
}

fn main() {
    use std::hint::black_box;
    let mut cases = Vec::new();
    for line in std::fs::read_to_string("oracle/vectors.jsonl")
        .unwrap()
        .lines()
    {
        let row: Value = serde_json::from_str(line).unwrap();
        if row["op"] != "send" {
            continue;
        }
        let doc: Value = serde_json::from_str(row["doc"].as_str().unwrap()).unwrap();
        let args: Vec<String> = serde_json::from_value(row["args"].clone()).unwrap();
        let rust = program(&doc);
        let bundles = doc
            .as_object()
            .unwrap()
            .iter()
            .map(|(s, v)| {
                (
                    s.clone(),
                    lowered::Delivery {
                        messages: v.to_string(),
                    },
                )
            })
            .collect();
        let laser = lowered::Plan {
            facts: lowered::Facts {
                worlds: lowered::Worlds { bundles },
            },
            plan: program(&doc).plan,
        };
        let answer = message::send(&rust, &args);
        assert_eq!(answer, lowered::adapter::send(&laser, &args));
        let ok = answer.is_ok();
        assert_eq!(ok, row["ok"].as_bool().unwrap());
        assert_eq!(
            answer.unwrap_or_else(|s| s),
            row["answer"].as_str().unwrap()
        );
        cases.push((rust, laser, args, ok));
    }
    println!("outcome,cases,repetitions,pair,rust_ns,rust_bytes,k_ns,k_bytes,rust_control_ns,rust_control_bytes");
    for ok in [true, false] {
        let rows: Vec<_> = cases.iter().filter(|row| row.3 == ok).collect();
        assert!(!rows.is_empty());
        let repetitions = 2000;
        let measure = |laser: bool| {
            let now = std::time::Instant::now();
            BYTES.store(0, Relaxed);
            for _ in 0..repetitions {
                for (r, k, args, _) in &rows {
                    let s = if laser {
                        lowered::adapter::send(black_box(k), black_box(args))
                    } else {
                        message::send(black_box(r), black_box(args))
                    };
                    drop(black_box(s));
                }
            }
            (now.elapsed().as_nanos(), BYTES.load(Relaxed))
        };
        black_box(measure(false));
        black_box(measure(true));
        for i in 0..7 {
            let (a, b) = if i % 2 == 0 {
                (measure(false), measure(true))
            } else {
                let b = measure(true);
                (measure(false), b)
            };
            let c = measure(false);
            println!(
                "{},{},{repetitions},{i},{},{},{},{},{},{}",
                if ok { "answer" } else { "refusal" },
                rows.len(),
                a.0,
                a.1,
                b.0,
                b.1,
                c.0,
                c.1
            );
        }
    }
}
