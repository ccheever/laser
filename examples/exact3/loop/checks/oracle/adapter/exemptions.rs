pub(super) fn apply(inputs: &Inputs, report: &mut CheckReport) -> Result<(), String> {
    let text = inputs.get(FILE).map(|i| i.bytes().map(String::from_utf8_lossy))
        .transpose()?.unwrap_or_default();
    let table: Table = toml::from_str(&text).map_err(|e| crate::table_error(FILE, e))?;
    let mut removed = vec![0; report.findings.len()];
    let mut keys = Vec::new();
    let mut ids = std::collections::HashMap::new();
    for f in &report.findings {
        let id = ids.len() as u64;
        keys.extend([*ids.entry(&f.file).or_insert(id), f.line as u64]);
    }
    for (index, row) in table.exemption.into_iter().enumerate() {
        if !k::lo_checks_exemption_path(row.path.as_bytes()).unwrap() {
            return Err(format!("path {:?} must be a nonempty repository-relative path",row.path));
        }
        if !k::lo_checks_exemption_row(row.category.as_bytes(), row.reason.as_bytes()).unwrap() {
            return Err("privacy exemptions need a category and a reason".into());
        }
        let pattern = Regex::new(&row.line_pattern)
            .map_err(|e| format!("privacy exemption row {}: {e}", index+1))?;
        let mut hits = vec![0; removed.len()];
        for (i,f) in report.findings.iter().enumerate() {
            if k::lo_checks_eligible(f.file.as_bytes(),row.path.as_bytes(),
                                     f.category.as_bytes(),row.category.as_bytes()).unwrap() {
                if let Some(input) = inputs.get(&f.file) {
                    let lines=String::from_utf8_lossy(input.bytes()?);
                    let span=k::lo_checks_line(lines.as_bytes(),f.line as u64).unwrap();
                    if span!=u64::MAX {
                        hits[i]=pattern.is_match(super::span(&lines,span)) as u8;
                    }
                }
            }
        }
        let n=k::lo_checks_exemptions(&keys,&hits,&mut removed).unwrap();
        report.exemptions.push(Count{row:index+1,path:row.path,category:row.category,
            reason:row.reason,exempted_lines:usize::try_from(n).unwrap()});
    }
    drop(ids);
    let mut mask=removed.into_iter();
    report.findings.retain(|_| mask.next()==Some(0));
