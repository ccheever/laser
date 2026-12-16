fn advice_vectors(path: &Path) {
    for (i, source) in advice_cases().iter().enumerate() {
        std::fs::write(path, source).unwrap();
        let result = contract::compile_path_advised(path, true, contract_lower::Profile::Web);
        let ranks: Vec<_> = result
            .compiled
            .1
            .iter()
            .map(contract::warning_rank)
            .collect();
        let mut original = ranks.clone();
        original.reverse();
        let mut ids: Vec<_> = (0..ranks.len()).collect();
        ids.sort_by_key(|&j| original[j]);
        let errors = result.compiled.0.err().unwrap_or_default().len();
        let surfaces = result
            .surfaces
            .map(|x| x.findings.len() as i64)
            .unwrap_or(-1);
        println!(
            "{i}\t{errors}\t{surfaces}\t{}\t{original:?}\t{ids:?}",
            result.clocks.len()
        );
    }
}
