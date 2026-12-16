pub fn unified(path: &str, before: &str, after: &str) -> String {
    if FORCE_PAGES
        || [path, before, after]
            .iter()
            .any(|field| field.len() > WINDOW)
    {
        return paged_diff(path.as_bytes(), before.as_bytes(), after.as_bytes());
    }
    let mut words = Vec::new();
    let mut dst = Vec::new();
    let mut need = [0; 2];
    loop {
        let n = cli_k::cli_unified(
            path.as_bytes(),
            before.as_bytes(),
            after.as_bytes(),
            &mut words,
            &mut dst,
            &mut need,
        )
        .expect("K diff trap");
        if n == -3 || need.iter().any(|&size| size > WINDOW as u64) {
            return paged_diff(path.as_bytes(), before.as_bytes(), after.as_bytes());
        }
        if n != -1 {
            dst.truncate(usize::try_from(n).expect("K diff rejected input"));
            return String::from_utf8(dst).unwrap();
        }
        assert!(need[0] > words.len() as u64 || need[1] > dst.len() as u64);
        words.resize(need[0] as usize, 0);
        dst.resize(need[1] as usize, 0);
    }
}

const FORCE_PAGES: bool = false;
const WINDOW: usize = 1 << 20;

fn paged_diff(path: &[u8], before: &[u8], after: &[u8]) -> String {
    let mut state = [0u64; 46];
    let mut memory = Vec::<u64>::new();
    let mut output = Vec::new();
    let mut dst = vec![0; WINDOW.max(128)];
    let window = |bytes: &'_ [u8], at: u64| {
        let at = at as usize;
        at..bytes.len().min(at.saturating_add(WINDOW))
    };
    loop {
        let cells = [4, 5, 6, 7].map(|i| memory.get(state[i] as usize).copied().unwrap_or(0));
        let a = &before[window(before, state[1])];
        let b = &after[window(after, state[2])];
        let p = &path[window(path, state[3])];
        let n = cli_k::cli_wide_diff(
            &mut state,
            &cells,
            a,
            b,
            p,
            before.len() as u64,
            after.len() as u64,
            path.len() as u64,
            &mut dst,
        )
        .unwrap();
        if n == -1 {
            return String::from_utf8(output).unwrap();
        }
        if state[9] != 0 {
            let start = state[8] as usize;
            let count = state[9] as usize;
            let end = start + count;
            if memory.len() < end {
                memory.resize(end, 0);
            }
            memory[start..end].copy_from_slice(&state[10..10 + count]);
        }
        output.extend_from_slice(&dst[..n as usize]);
    }
}
