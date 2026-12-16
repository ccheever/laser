// Integration only. Store a set per test thread. Never use these counters
// for the benchmark or syscall replay, which run without DELIVERY_HITS.
fn observed(symbol:&'static str){
    use std::{cell::RefCell,collections::BTreeSet,io::Write};
    thread_local!{
        static HITS:RefCell<(Option<std::path::PathBuf>, BTreeSet<&'static str>)>=
            RefCell::new((std::env::var_os("DELIVERY_HITS").map(Into::into),BTreeSet::new()));
    }
    HITS.with(|slot|{
        let mut state=slot.borrow_mut();
        let (Some(dir),seen)=&mut *state else{return};
        if !seen.insert(symbol){return;}
        let thread=std::thread::current();
        let Some(name)=thread.name() else{return};
        if !name.bytes().all(|c|c.is_ascii_alphanumeric() || c==b'_' || c==b':'){return;}
        let mut out=std::fs::OpenOptions::new().append(true).create(true).open(dir.join(name)).unwrap();
        out.write_all(format!("{symbol}\n").as_bytes()).unwrap();
    });
}

// Used only by the separate response-dependence tests. A regular call is
// unchanged. In a challenge the K function runs, then its reply is inverted.
thread_local! {
    static INVERT: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}
fn flip(name:&'static str, answer:bool)->bool {
    INVERT.with(|slot| {
        if slot.get()==Some(name) {
            slot.set(None);
            !answer
        } else { answer }
    })
}
pub fn challenge(name:&'static str, expected:bool, mut run:impl FnMut()->bool) {
    assert_eq!(run(),expected,"wrong ordinary result for {name}");
    INVERT.with(|slot| slot.set(Some(name)));
    let changed=run();
    INVERT.with(|slot| assert!(slot.take().is_none(),"skipped K entry {name}"));
    assert_eq!(changed,!expected,"ignored result of {name}");
}

// A target is one caller, not one symbol. No allocation or file activity
// on the signed journey. The test binary runs once per intervention.
#[track_caller]
fn site(symbol:&'static str,after:bool) -> u8 {
    use std::{cell::RefCell,collections::BTreeSet,io::Write};
    thread_local! {
        static CONFIG:(Option<std::path::PathBuf>,Option<String>)=(
            std::env::var_os("DELIVERY_SITES").map(Into::into),
            std::env::var("DELIVERY_TRIAL").ok());
        static LOG:RefCell<BTreeSet<String>>=RefCell::new(BTreeSet::new());
    }
    let at=std::panic::Location::caller();
    CONFIG.with(|(dir,target)| {
        if dir.is_none() && target.is_none() {return 0;}
        let file=at.file().rsplit('/').next().unwrap();
        let key=format!("{}:{}:{}",file,at.line(),symbol);
        if let Some(target)=target {
            if let Some(mode)=target.strip_prefix(&key).and_then(|v|v.strip_prefix('/')) {
                if !after {return mode.parse().unwrap();}
                LOG.with(|log|{
                    if log.borrow_mut().insert(key.clone()) {
                        std::fs::write(std::env::var_os("DELIVERY_MARK").unwrap(), &key).unwrap();
                    }
                });
                return mode.parse().unwrap()
            }
        }
        if !after {return 0;}
        if let (Some(dir),Some(name))=(dir,std::thread::current().name()) {
            if name.bytes().all(|c|c.is_ascii_alphanumeric() || c==b'_' || c==b':') &&
               LOG.with(|log|log.borrow_mut().insert(key.clone())) {
                let mut out=std::fs::OpenOptions::new().append(true).create(true).open(dir.join(name)).unwrap();
                writeln!(out,"{}",key).unwrap();
            }
        }
        0
    })
}

// For a single target, record the ordinary ABI reply stream in the
// passing test. A fresh process substitutes it from Rust at that target
// only. The replay must leave no live marker even if the test still passes.
fn capture(bytes: &[u8]) {
    use std::io::Write;
    let path=std::env::var_os("DELIVERY_RECORD").unwrap();
    std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap()
        .write_all(bytes).unwrap();
}

fn replay<const N:usize>() -> [u8;N] {
    use std::{cell::RefCell, io::Read};
    thread_local! {
        static INPUT: RefCell<std::io::BufReader<std::fs::File>>=RefCell::new(
            std::io::BufReader::new(std::fs::File::open(std::env::var_os("DELIVERY_RECORD").unwrap()).unwrap()));
    }
    thread_local! {
        static MARK: ()=std::fs::write(std::env::var_os("DELIVERY_BYPASS").unwrap(),b"replayed").unwrap();
    }
    let mut buf=[0;N];
    INPUT.with(|input|input.borrow_mut().read_exact(&mut buf).unwrap());
    MARK.with(|_|());
    buf
}
