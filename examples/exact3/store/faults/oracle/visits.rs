use exact_store_faults::{record_prefixes, record_result, Finding, Report, Subject};
fn explore<S: Subject>(seed: u64, script: &[Step], limits: Limits) -> Result<Report, Finding> {
    let result = exact_store_faults::explore::<S>(seed, script, limits);
    record_prefixes(script);
    match &result {
        Ok(report) => record_result(*report, None),
        Err(f) => record_result(f.report, Some(f)),
    }
    result
}
fn replay<S: Subject>(script: &[Step], line: &str) -> Option<Finding> {
    let result = exact_store_faults::replay::<S>(script, line);
    if let Some(f) = &result {
        record_result(f.report, Some(f))
    }
    result
}
