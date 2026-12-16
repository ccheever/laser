pub(super) fn host_artifacts(outputs: &[String]) -> Result<HostInputs> {
    use crate::at_bridge as k;
    let mut data = Vec::new();
    let mut cuts = vec![0];
    for output in outputs {
        data.extend_from_slice(output.as_bytes());
        cuts.push(u32::try_from(data.len()).expect("Cargo stream length"));
    }
    let mut tape = vec![0; data.len()];
    let limit = u32::MAX as usize;
    let mut canonical = vec![0; data.len().saturating_add(256).min(limit)];
    let mut scratch = vec![0; canonical.len()];
    let mut dst = vec![0; canonical.len()];
    let mut paths = [k::AtSpan::default(); 3];
    let mut result = [k::AtHostInputs::default()];
    loop {
        let code = k::at_catalogue_host_artifacts(&data, &cuts, &mut tape, &mut canonical,
            &mut scratch, &mut dst, &mut paths, &mut result).expect("K host selection");
        if code == 5 {
            let capacity = canonical.len().saturating_mul(2).min(limit);
            if capacity == canonical.len() {
                return Err("host artifacts exceed JSON buffer capacity".into());
            }
            canonical.resize(capacity, 0);
            scratch.resize(canonical.len(), 0);
            dst.resize(canonical.len(), 0);
            continue;
        }
        if code != 0 {
            let n = k::at_host_error(code, &mut dst).expect("K host diagnostic");
            assert!(n > 0);
            dst.truncate(n as usize);
            return Err(String::from_utf8(dst).expect("K host diagnostic UTF-8").into());
        }
        let path = |slot: u32| {
            let span = paths[slot as usize];
            let start = span.start as usize;
            PathBuf::from(std::str::from_utf8(&dst[start..start + span.length as usize])
                .expect("K host path UTF-8"))
        };
        let row = result[0];
        return Ok(HostInputs { check: path(row.check), session: path(row.session),
            development: path(row.development) });
    }
}
