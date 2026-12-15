pub fn check_session(entry: &Path, session: &mut contract::CompileSession) -> Vec<Diagnostic> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static EPOCH: AtomicU64 = AtomicU64::new(1);
    let epoch = EPOCH.fetch_add(1, Ordering::Relaxed);
    let mut state = [0u64; 5];
    assert_eq!(k::web_census_begin(epoch, 1, &mut state).unwrap(), 3);
    let complete = |op: u64, succeeded: bool, state: &mut [u64; 5]| {
        let status = k::web_census_complete(epoch, op, 1, if succeeded { 0 } else { 5 }, state).unwrap();
        assert!(matches!(status, 0 | 3 | 5));
        assert_eq!(status as u64, state[4] >> 32);
        state[4] as u32
    };
    assert_eq!(state[4] as u32, 1);
    let app = entry.parent().unwrap_or(Path::new("."));
    let canonical = app.canonicalize();
    assert_eq!(complete(1, canonical.is_ok(), &mut state), 2);
    let root = if state[3] == 1 { app.to_owned() } else { canonical.unwrap() };
    let path = match (entry.to_str(), root.to_str(), entry.file_name().map(|s| s.to_str())) {
        (Some(orig), Some(base), name) if name != Some(None) => {
            let name = name.flatten().unwrap_or_default();
            let mut dst = vec![0; orig.len() + base.len() + name.len() + 1];
            let n = k::web_check_source(orig.as_bytes(),base.as_bytes(),name.as_bytes(),&mut dst).unwrap();
            std::path::PathBuf::from(census_text(&dst,n))
        }
        _ => entry.file_name().map(|s| root.join(s)).unwrap_or_else(|| entry.to_owned()),
    };
    let entry = path.as_path();
    let result = session.compile_path_mapped_with_omissions(entry, false);
    let compiled = match complete(2, result.is_ok(), &mut state) {
        3 => result.ok().unwrap(),
        4 => return result.err().unwrap().into_iter().map(|e| compile_refusal(e,entry,&root)).collect(),
        _ => unreachable!(),
    };
    let options = crate::Build { app: root.clone(), out: Default::default(), development: false, fragment: None };
    let result = crate::prepare_checked(&options, &mut Default::default(), Some(&compiled));
    let mut findings = match complete(3,result.is_ok(),&mut state) {
        5 => return result.ok().unwrap().warnings.into_iter()
            .filter(|w| k::web_census_warning(w.id.as_bytes()).unwrap()).collect(),
        6 => result.err().unwrap(),
        _ => unreachable!(),
    };
    let mut names = Vec::new();
    let mut ends = Vec::new();
    let mut files = Vec::new();
    for (file, _) in compiled.1.compiled_sources() {
        let (display,relative) = match (root.to_str(),file.to_str()) {
            (Some(base), Some(value)) => {
                let key = k::web_check_session(base.as_bytes(),value.as_bytes()).unwrap();
                if key == -1 { continue; }
                assert!(key >= 0);
                (Path::new(&value[(key >> 32) as usize..]),Path::new(&value[key as u32 as usize..]))
            }
            _ => {
                let Ok(display) = file.strip_prefix(root.parent().unwrap_or(&root)) else { continue };
                let Ok(relative) = file.strip_prefix(&root) else { continue };
                (display,relative)
            }
        };
        names.extend_from_slice(display.as_os_str().as_encoded_bytes());
        ends.push(u32::try_from(names.len()).unwrap());
        files.push(relative.to_owned());
    }
    for range in findings.iter_mut().filter_map(|finding| finding.range.as_mut()) {
        let i = k::web_census_source_index(range.file.as_bytes(),&names,&ends).unwrap();
        if i != -1 {
            range.file = files[usize::try_from(i).unwrap()].to_string_lossy().into_owned();
        }
    }
    findings
}
