#[path = "adapter/lib.rs"]
mod adapter;

fn input(s: &str) -> String {
    let v = (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect();
    String::from_utf8(v).unwrap()
}

fn main() {
    // Use the same oracle and byte comparisons with and without each K call.
    let mut matched = [true; 5];
    let mut reached = [false; 5];
    for row in include_str!("vectors.tsv").lines() {
        let v: Vec<_> = row.split('\t').collect();
        let data = input(v[2]);
        let expected = input(v[3]);
        let (index, answer) = match v[0] {
            "shadow" => (0, adapter::shadow_css(&data)),
            "light" => (1, adapter::light_scope_css(&input(v[1]), &data)),
            "history" => (
                2,
                adapter::embed_adapter(v[1].parse::<u32>().unwrap().into(), &data),
            ),
            "defaults" => {
                let mode = adapter::HistoryMode::default();
                let options = adapter::EmbedBuild::default();
                matched[3] = mode as u8 == expected.as_bytes()[0];
                matched[4] = options.history as u8 == expected.as_bytes()[1]
                    && options.custom_element.is_some() as u8 == expected.as_bytes()[2];
                reached[3] = true;
                reached[4] = true;
                continue;
            }
            _ => unreachable!(),
        };
        reached[index] = true;
        matched[index] &= answer == expected;
    }
    assert!(reached.iter().all(|&x| x));
    for (i, result) in matched.iter().enumerate() {
        if !result {
            println!("{i}");
        }
    }
    if matched.contains(&false) {
        std::process::exit(1);
    }
}
