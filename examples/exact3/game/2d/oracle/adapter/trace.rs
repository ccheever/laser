// Keep the first visit to each checked binding on each test thread.
// Write one file per thread so parallel test binaries never interleave.
fn g2_visit(index: u32, name: &str, words: &[u32]) {
    use std::io::Write;
    thread_local! {static VISITS:std::cell::Cell<[u128;2]>=const{std::cell::Cell::new([0;2])};}
    let word = (index / 128) as usize;
    let bit = 1u128 << (index % 128);
    let seen = VISITS.with(|s| {
        let mut words = s.get();
        words[word] |= bit;
        s.replace(words)[word]
    });
    if seen & bit != 0 {
        return;
    }
    let Some(root) = std::env::var_os("G2_VISITS") else {
        return;
    };
    let current = std::thread::current();
    let Some(test) = current.name() else { return };
    let file =
        std::path::PathBuf::from(root).join(format!("{}-{:?}", std::process::id(), current.id()));
    let mut out = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(file)
        .unwrap();
    let exe = std::env::current_exe().unwrap();
    write!(
        out,
        "{}\t{test}\t{name}",
        exe.file_name().unwrap().to_str().unwrap()
    )
    .unwrap();
    for w in words {
        write!(out, "\t{w}").unwrap();
    }
    writeln!(out).unwrap();
}
