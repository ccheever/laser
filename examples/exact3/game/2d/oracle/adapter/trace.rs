// Keep the first visit to each checked binding on each test thread.
// Write one file per thread so parallel test binaries never interleave.
#[track_caller]
fn g2_visit(index: u32, name: &'static str, words: &[u32]) {
    let location=std::panic::Location::caller();
    SITES.with(|s| {
        let mut counter=s.borrow_mut();
        if counter.output.is_some() { *counter.hits.entry((name,location)).or_default()+=1; }
    });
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

// A symbol set alone cannot distinguish two wrappers sharing one ABI
// binding, or a branch that silently performs half the calls in Rust.
#[derive(Default)]
struct SiteCounts {
    hits:std::collections::BTreeMap<(&'static str,&'static std::panic::Location<'static>),u64>,
    output:Option<(std::path::PathBuf,String,String)>,
}
impl SiteCounts {
    fn open()->Self {
        let mut s=Self::default();
        if let Some(dir)=std::env::var_os("G2_SITES") {
            let t=std::thread::current();
            if let Some(name)=t.name() {
                let path=std::path::PathBuf::from(dir).join(format!("{}-{:?}",std::process::id(),t.id()));
                let exe=std::env::current_exe().unwrap();
                s.output=Some((path,exe.file_name().unwrap().to_str().unwrap().into(),name.into()));
            }
        }
        s
    }
}
impl Drop for SiteCounts {
    fn drop(&mut self) {
        use std::io::Write;
        if let Some((path,exe,test))=&self.output {
            let mut out=std::io::BufWriter::new(std::fs::File::create(path).unwrap());
            for ((name,site),n) in &self.hits {
                let file=std::path::Path::new(site.file()).file_name().unwrap().to_str().unwrap();
                writeln!(out,"{exe}\t{test}\t{name}\t{file}\t{}\t{n}",site.line()).unwrap();
            }
            out.flush().unwrap();
        }
    }
}
thread_local! { static SITES: std::cell::RefCell<SiteCounts>=std::cell::RefCell::new(SiteCounts::open()); }
