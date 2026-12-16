use super::{k, CheckReport};

pub(super) fn scan(file: &str, text: &str, report: &mut CheckReport) {
    let mut lines = vec![0; 8];
    let n = loop {
        let count = k::lo_checks_substitutes(file.as_bytes(), text.as_bytes(), &mut lines).unwrap();
        let n = usize::try_from(count).unwrap();
        if n <= lines.len() {
            break n;
        }
        lines.resize(n, 0);
    };
    for &line in &lines[..n] {
        report.finding(file, line as usize, "package-substitute", "scripts/gate check");
    }
}
