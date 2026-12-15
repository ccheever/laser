// Run inside the stock crate. Access to private functions is test-only.
fn decoded(text: &str) -> String {
    let bytes = (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect();
    String::from_utf8(bytes).unwrap()
}

#[test]
fn stock_vector_answers() {
    let shop = contract::compile(include_str!(
        "../../apps/web-fixture/turn-shop/app.contract"
    ))
    .unwrap();
    let saves =
        contract::compile(include_str!("../../apps/web-fixture/saves/app.contract")).unwrap();
    let active = crate::plan::Plan::new(&shop);
    let passive = crate::plan::Plan::new(&saves);
    active.facts.binding_graph.set(true);
    passive.facts.binding_graph.set(true);
    assert!(crate::leaf_updates::enabled(&active));
    assert!(!crate::leaf_updates::enabled(&passive));
    let mut output = String::new();
    let input = std::fs::read_to_string(std::env::var("DERIVES_INPUT").unwrap()).unwrap();
    for line in input.lines() {
        let parts = line.split('\t').collect::<Vec<_>>();
        let answer = match parts.as_slice() {
            ["runtime", scope, journal] => {
                crate::derive::runtime(*scope == "1", *journal == "1").unwrap()
            }
            ["leaf", mode, flags, source] => {
                active.facts.flat_view.set(*flags == "1");
                let text = decoded(source);
                let result = match *mode {
                    "0" => crate::leaf_updates::wire(&passive, text),
                    "1" => crate::leaf_updates::turn(&active, text),
                    "2" => crate::leaf_updates::wire(&active, text),
                    "4" => crate::leaf_updates::stock_instrument(&text),
                    _ => unreachable!(),
                };
                output.push_str(&format!("{}\t", if result.is_err() { 1 } else { 0 }));
                result.unwrap_or_else(|e| e)
            }
            ["field", "1", sense, text] => {
                let yes = crate::visit_writes::stock_autofill(&decoded(text), *sense == "1");
                output.push_str(if yes { "01\n" } else { "00\n" });
                continue;
            }
            _ => unreachable!(),
        };
        for b in answer.as_bytes() {
            use std::fmt::Write;
            write!(&mut output, "{b:02x}").unwrap();
        }
        output.push('\n');
    }
    std::fs::write(std::env::var("DERIVES_OUTPUT").unwrap(), output).unwrap();
}
