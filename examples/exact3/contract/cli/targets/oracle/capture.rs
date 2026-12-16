pub(crate) fn record(kind: &str, input: &[u8], output: &[u8]) {
    use std::io::Write;
    let Some(path) = std::env::var_os("TARGETS_CAPTURE") else { return };
    let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    let thread = std::thread::current();
    let line = format!("{}\t{}\t{}\t{}\n", thread.name().unwrap_or("-"), kind, hex(input), hex(output));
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

pub fn field(dst: &mut Vec<u8>, value: &str) -> u32 {
    let offset = u32::try_from(dst.len()).unwrap();
    dst.extend((value.len() as u32).to_le_bytes());
    dst.extend(value.as_bytes());
    offset
}

pub fn target_results(plan: &exact_plan::Plan, target: &str, requests: &[u8], replies: &[serde_json::Value],
    indices: &[usize], errors: &[crate::CompileError]) {
    use crate::preflight::transport::target_packet;
    record("target", &target_packet(plan, target, None), requests);
    let mut bytes = vec![];
    let mut words = vec![];
    assert_eq!(indices.len(), errors.len());
    for (i, error) in indices.iter().zip(errors) {
        words.extend([field(&mut bytes, error.pass), field(&mut bytes,&error.id), field(&mut bytes, &error.message),
            *i as u32, u32::MAX, 0]);
    }
    words.push(errors.len() as u32);
    bytes.extend(words.into_iter().flat_map(u32::to_le_bytes));
    record("target", &target_packet(plan, target, Some(replies)), &bytes);
}
