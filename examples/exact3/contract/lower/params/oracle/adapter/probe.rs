fn probe_stem<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let table = cl_ffi::pairs(names.map(|s| (s, "")));
    let mut used = vec![0; table.len() / 8 + 1];
    let mut dst = vec![0; 21];
    let n = cl_ffi::cl_params_stem(&table, &mut used, &mut dst).unwrap();
    cl_ffi::string(dst, n)
}
fn probe_plan(count: usize, changes: &[u32]) -> Vec<u32> {
    let mut plan = vec![0; count + 2];
    let id = cl_ffi::cl_params_probe(0, changes, &mut plan).unwrap();
    assert_eq!(id, 1);
    plan
}
fn probe_tables(
    design: &exact_forma::Design,
    at: &[(usize, &exact_forma::At<String>)],
    stem: &str,
) -> exact_forma::Design {
    let changes = at
        .iter()
        .map(|(i, _)| u32::try_from(*i).unwrap())
        .collect::<Vec<_>>();
    let plan = probe_plan(design.params.len(), &changes);
    let mut probe = design.clone();
    if plan[0] == 1 {
        for (row, &change) in probe.params.iter_mut().zip(&plan[2..]) {
            if change != u32::MAX {
                row.value = at[change as usize].1.clone();
                row.whens.clear();
            }
        }
    }
    if plan[1] == 1 {
        for (k, d) in design.dials.iter().enumerate() {
            let at = |value: String| exact_forma::At {
                value,
                line: u32::MAX - k as u32,
                col: 1,
            };
            probe.tokens.push(exact_forma::Token {
                name: at(format!("{stem}.dial{k}")),
                kind: None,
                value: at(d.name.value.clone()),
                whens: Vec::new(),
                meta: Vec::new(),
            });
        }
    }
    probe
}
