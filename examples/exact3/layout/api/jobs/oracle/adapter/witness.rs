// Compiled into the disposable binding only. Record successful calls by
// test, then challenge one answer in an isolated run of that same test.
mod witness {
    use std::{cell::RefCell, collections::{BTreeMap, BTreeSet}, panic::Location, env, fs, io::Write, path::PathBuf};

    #[derive(Default)]
    struct State {
        hits: Option<PathBuf>,
        seen: BTreeSet<(&'static str, &'static Location<'static>)>,
        calls: BTreeMap<&'static str, usize>,
        selected: String,
        occurrence: usize,
        after: usize,
        mode: String,
    }

    thread_local! {
        static STATE: RefCell<State> = RefCell::new(State {
            hits: env::var_os("LA_JOBS_HITS").map(PathBuf::from),
            selected: env::var("LA_JOBS_CHALLENGE").unwrap_or_default(),
            mode: env::var("LA_JOBS_MODE").unwrap_or_default(),
            occurrence: env::var("LA_JOBS_OCCURRENCE").map_or(1, |n| n.parse().unwrap()),
            ..State::default()
        });
    }
    fn label(site: &Location<'_>) -> String {
        let file = site.file().rsplit('/').next().unwrap();
        format!("{file}:{}", site.line())
    }

    pub fn enter(name: &'static str, site: &Location<'_>, args: impl FnOnce() -> String) -> String {
        STATE.with_borrow_mut(|s| {
            if s.selected.is_empty() {return String::new()}
            if s.after > 0 {
                // Only downstream inputs count. Never include the challenged
                // reply, the return of this hook, or a hit marker in the trace.
                if s.after < 65 {
                    use std::hash::{Hasher,Hash};
                    let mut h=std::collections::hash_map::DefaultHasher::new();
                    args().hash(&mut h);
                    eprintln!("JOB-NEXT {name} {}",h.finish());
                    s.after+=1;
                }
            } else if name==s.selected {
                s.occurrence-=1;
                if s.occurrence==0 {
                    s.after=1;
                    eprintln!("JOB-ENTER {name} {}", label(site));
                    return s.mode.clone();
                }
            }
            String::new()
        })
    }
    pub fn record(name: &'static str, site: &'static Location<'static>) {
        STATE.with_borrow_mut(|s| {
            if let Some(dir)=&s.hits {
                let occurrence = s.calls.entry(name).or_default();
                *occurrence += 1;
                if s.seen.insert((name, site)) {
                    let mut f=fs::OpenOptions::new().create(true).append(true).open(dir.join(name)).unwrap();
                    let row=format!("{}\t{}\t{}\t{}\n",env::current_exe().unwrap().display(),
                                    std::thread::current().name().unwrap_or(""), label(site), occurrence);
                    f.write_all(row.as_bytes()).unwrap();
                }
            }
        });
    }
}
