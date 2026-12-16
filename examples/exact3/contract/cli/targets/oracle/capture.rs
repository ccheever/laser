pub(crate) fn record(kind: &str, input: &[u8], output: &[u8]) {
    use std::io::Write;
    let Some(path) = std::env::var_os("TARGETS_CAPTURE") else { return };
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    let line = format!("{}\t{}\t{}\n", kind, hex(input), hex(output));
    let mut f = std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
    f.write_all(line.as_bytes()).unwrap();
}

pub(crate) fn findings(errors: &[crate::PreflightDiagnostic]) -> Vec<u8> {
    let mut data = Vec::new();
    for e in errors {
        for s in [&e.code, &e.pointer, &e.remedy, e.name.as_ref().unwrap()] {
            data.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
            data.extend(s.as_bytes());
        }
    }
    data
}
