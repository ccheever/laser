use exact_plan::*;
pub fn cases() {
    generate(false)
}
pub fn polls() {
    generate(true)
}
fn generate(polls: bool) {
    let mut p =
        contract::compile("component App\n  view\n    view grid-template-columns=\"1fr 1fr\"\n")
            .unwrap();
    let base = p
        .bindings
        .iter()
        .find(|b| {
            exact_core_plan::grid_templates::<true>(&p, b)
                .next()
                .is_some()
        })
        .unwrap();
    let mut options = vec![];
    for word in [
        "none",
        "1fr 2fr",
        "minmax(0,1fr)",
        "not-a-size",
        "repeat(4097, 1fr)",
    ] {
        let id = StrId(p.strings.len() as u32);
        p.strings.push(word);
        let mut asm = asm::Asm::new();
        asm.str(id);
        let bytes = asm.finish();
        let expr = Code {
            offset: p.code.len() as u32,
            len: bytes.len() as u32,
        };
        p.code.to_mut().extend_from_slice(&bytes);
        options.push(BindingsRow { expr, ..base });
    }
    for seq in [
        vec![],
        vec![0],
        vec![1, 2],
        vec![2, 1, 0],
        vec![2, 2, 1, 0, 2],
        vec![3],
        vec![0, 4],
        vec![3, 1],
    ] {
        p.bindings.to_mut().clear();
        for i in seq {
            p.bindings.to_mut().push(options[i]);
        }
        let inputs = p
            .bindings
            .iter()
            .flat_map(|b| exact_core_plan::grid_templates::<true>(&p, &b))
            .collect::<Vec<_>>();
        let ids = inputs.iter().map(|v| v.0).collect::<Vec<_>>();
        let responses = inputs
            .iter()
            .map(|v| probes::tracks(v.1).is_some())
            .collect::<Vec<_>>();
        let answer = probes::configured(&p);
        if polls {
            let strings = inputs
                .iter()
                .map(|&(_, raw)| {
                    let css = exact_kernel_style::style::GridTracks::parse(raw)
                        .map(|g| g.css().to_owned());
                    let words = probes::tracks(raw).map(|ts| {
                        ts.into_iter()
                            .flat_map(super::values::record)
                            .collect::<Vec<_>>()
                    });
                    (css, words)
                })
                .collect::<Vec<_>>();
            println!("{}", serde_json::json!(["grid_step", ids, strings, answer]));
            continue;
        }
        println!(
            "{}",
            serde_json::json!(["configure", ids, responses, answer])
        );
    }
}
