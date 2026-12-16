struct Directory;
const ERROR_SHARING_VIOLATION: u32 = 32;
const ERROR_DIR_NOT_EMPTY: u32 = 145;
fn attempts() -> u32 {
    TRACE.with(|t| t.borrow().len() as u32 / 2)
}
fn remove_pass(_: &Directory, _: &str) -> io::Result<()> {
    answer(effect(1, attempts()))
}
// Keep the exact sleep call and observe its duration without wall-clock timing.
mod std {
    pub use ::std::{cell, io, time};
    pub mod thread {
        pub fn sleep(duration: super::time::Duration) {
            assert_eq!(
                crate::effect(duration.as_millis() as u32, crate::attempts()),
                0
            );
        }
    }
}
// ORIGINAL 71-90
struct Target;
impl Target {
    fn open(&self) -> io::Result<Self> {
        Ok(Target)
    }
    fn as_raw_handle(&self) {}
}
enum FsResult {
    Text(String),
}
fn error(_: impl ::std::fmt::Display) -> io::Error {
    io::Error::other("host failure")
}
#[allow(non_snake_case)]
unsafe fn GetFinalPathNameByHandleW(_: (), _: *mut u16, count: u32, _: u32) -> u32 {
    effect(2, count)
}
fn realpath(path: &Target) -> io::Result<FsResult> {
// ORIGINAL 208-229
}
fn main() {
    pin::cases();
    let mut id = 0;
    for retry in [32, 145] {
        for n in 0..=5 {
            for last in [0, 2, 5, 32, 145] {
                let mut events = vec![retry, 0].repeat(n);
                events.push(last);
                script(&events);
                let result = remove(&Directory, "leaf")
                    .err()
                    .map_or(0, |e| e.raw_os_error().unwrap() as u32);
                emit("win_retry", id, 1, "", result);
                id += 1;
            }
        }
    }
    for (id, answers) in [
        vec![0],
        vec![1],
        vec![511],
        vec![512, 512],
        vec![513, 0],
        vec![512, 513, 514, 513],
        vec![1024, 1023],
    ]
    .iter()
    .enumerate()
    {
        script(answers);
        let result = realpath(&Target);
        println!("pub fn test_efs_final_{id}() -> bool:");
        TRACE.with(|t| {
            let events = t.borrow();
            for (i, &(_, cap, len)) in events.iter().enumerate() {
                let expected = if let Some(next) = events.get(i + 1) {
                    next.1
                } else if let Ok(FsResult::Text(ref text)) = result {
                    assert_eq!(text.len(), len as usize);
                    1
                } else {
                    0
                };
                println!(
                    "\tif efs_win_final(capacity: {cap}, length: {len})!={expected}: return false"
                );
            }
        });
        println!("\treturn true\n");
    }
    // K-only extremes and stale sleep completions.
    println!("pub fn test_efs_dword() -> bool:\n\treturn efs_win_final(capacity: 512, length: 4294967295)==4294967296\n");
    for (req, idx) in [(0, 0), (2, 5), (2, 6)] {
        println!("pub fn test_efs_stale_{idx}() -> bool:");
        println!("\tvar s=EfsWinStep(request: {req}, error: 5, index: {idx})");
        println!("\tif efs_win_retry(edit s:, result: 32): return false");
        println!("\treturn s.request=={req} and s.index=={idx} and s.error==5\n");
    }
}

mod pin {
    use super::{answer, effect, io, script, TRACE};
    struct Directory(usize);
    struct Target {
        parents: Vec<Directory>,
        leaf: Option<String>,
    }
    impl Directory {
        fn try_clone(&self) -> io::Result<Self> {
            answer(effect(1, 0))?;
            Ok(Self(0))
        }
        fn child(&self, name: &str, create: bool) -> io::Result<Self> {
            assert!(!create);
            assert_eq!(name, format!("part{}", self.0));
            answer(effect(2, self.0 as u32))?;
            Ok(Self(self.0 + 1))
        }
    }
    impl Target {
// ORIGINAL 35-48
    }
    pub fn cases() {
        let mut id = 0;
        for count in 0..=6usize {
            let names: Vec<_> = (0..count).map(|i| format!("part{i}")).collect();
            let parts: Vec<_> = names.iter().map(String::as_str).collect();
            for fail in 0..=count.max(1) {
                let mut events = vec![0; fail];
                events.push(5);
                script(&events);
                let result = Target::pin(&Directory(0), &parts);
                let (code, index) = match result {
                    Ok(t) => {
                        assert_eq!(t.leaf.as_deref(), parts.last().copied());
                        assert_eq!(t.parents.len(), t.parent().0 + 1);
                        (0, t.parent().0)
                    }
                    Err(e) => (e.raw_os_error().unwrap(), fail.saturating_sub(1)),
                };
                println!("pub fn test_efs_pin_{id}() -> bool:");
                println!("\tvar s=EfsWinStep(request: 1, error: 0, index: 0)");
                TRACE.with(|t| {
                    let events=t.borrow();
                    for (i,&(req,at,status)) in events.iter().enumerate() {
                        println!("\tif s.request!={req} or s.index!={at}: return false");
                        println!("\tif efs_win_pin(edit s:, count: {count}, result: {status})!={}: return false",i+1<events.len());
                    }
                });
                println!("\treturn s.request==0 and s.error=={code} and s.index=={index}\n");
                id += 1;
            }
        }
        for (i, (req, idx, count)) in [
            (0, 0, 2),
            (3, 0, 2),
            (2, 0, 0),
            (2, 0, 1),
            (2, 1, 1),
            (2, 2, 1),
        ]
        .into_iter()
        .enumerate()
        {
            println!("pub fn test_efs_pin_stale_{i}() -> bool:");
            println!("\tvar s=EfsWinStep(request: {req}, error: 0, index: {idx})");
            println!("\tif efs_win_pin(edit s:, count: {count}, result: 5): return false");
            println!("\treturn s.request=={req} and s.error==0 and s.index=={idx}\n");
        }
    }
}
