// Compiled in both the reference and linked web crate. Keep the wire
// comparison independent of the generated FFI and of the test driver.
#[test]
fn web_active_owner_cases() {
    use std::fmt::Write;
    let mut answers = String::new();
    for seed in 0..48 {
        let draft = if seed % 2 == 0 { "" } else { "é𝄞" };
        let mut source=format!("component App:\n  state n = {seed}\n  state draft = \"{draft}\"\n  action bump:\n    n = n + {}\n",seed+1);
        if seed & 2 != 0 {
            source.push_str("    draft = \"updated\"\n");
        }
        source.push_str("  action edit(value: string):\n    draft = value\n  view:\n    column:\n      text n.toString() testId=\"n\"\n");
        if seed & 4 != 0 {
            source.push_str("      button \"Add\" press=bump testId=\"b\"\n");
        }
        if seed & 8 != 0 {
            source.push_str("      input value=draft input=edit aria-label=\"Draft\" testId=\"field\"\n      text draft testId=\"copy\"\n");
        }
        if seed >= 32 {
            source.push_str(
                "      input value=\"preset\" input=edit aria-label=\"Other\" testId=\"other\"\n",
            );
        }
        let compiled = contract::compile(&source).unwrap_or_else(|e| panic!("{source} {e:?}"));
        let plan = crate::plan::Plan::new(&compiled);
        let mut page = crate::active::Active::default();
        let mut census = crate::census::Census::default();
        write!(answers, "{seed} {}", crate::active::admits_text_plan(&plan)).unwrap();
        for pass in 0..2 {
            for i in 0..plan.nodes.len() {
                let id = if pass == 1 {
                    i
                } else {
                    plan.nodes.len() - i - 1
                };
                let marked = page.node(
                    &plan,
                    exact_plan::NodesId(id as u32),
                    false,
                    seed & 1 == 0,
                    seed & 16 != 0,
                    &mut census,
                );
                write!(answers, " {marked}").unwrap();
            }
            let mut cold = crate::control::ColdControls::default();
            cold.press = pass == 1;
            cold.reader = seed & 2 != 0;
            cold.submit = seed & 16 != 0;
            let js = page.script(&plan, cold, &mut census);
            write!(answers, " {} {js:?}", census.refusals.len()).unwrap();
        }
        answers.push('\n');
    }
    std::fs::write(std::env::var_os("OWNER_OUTPUT").unwrap(), answers).unwrap();
}
