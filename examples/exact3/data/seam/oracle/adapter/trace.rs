// Attribute successful ABI calls to the enclosing adapter methods.
// Only the first occurrence of each edge per thread needs a disk write.
std::thread_local! {
    static ACTIVE: std::cell::RefCell<Vec<usize>> = const { std::cell::RefCell::new(Vec::new()) };
    static SEEN: std::cell::RefCell<std::collections::HashSet<(usize,&'static str)>> = Default::default();
}

pub struct Trace(usize);

pub fn watch(id: usize) -> Trace {
    ACTIVE.with_borrow_mut(|s|s.push(id));
    Trace(id)
}

fn returned(name: &'static str) {
    ACTIVE.with_borrow(|stack| SEEN.with_borrow_mut(|seen| {
        for &id in stack {
            if seen.insert((id,name)) {
                if let Some(dir)=std::env::var_os("SEAM_TRACE") {
                    std::fs::write(std::path::PathBuf::from(dir).join(format!("{id}-{name}")),[]).unwrap();
                }
            }
        }
    }));
}

impl Drop for Trace {
    fn drop(&mut self) {
        ACTIVE.with_borrow_mut(|s|assert_eq!(s.pop(),Some(self.0)));
    }
}

// Result controls run only in fresh test processes. Select a single
// enclosing method, never a call made by an unrelated adapter.
pub fn fault(name: &'static str) -> u8 {
    static SELECT: std::sync::OnceLock<Option<(usize,u8,String)>>=std::sync::OnceLock::new();
    let Some((id,mode,filter))=SELECT.get_or_init(||{
        let var=std::env::var("SEAM_RESULT_FAULT").ok()?;
        let mut parts=var.split(':');
        Some((parts.next()?.parse().ok()?,parts.next()?.parse().ok()?,parts.next().unwrap_or("").into()))
    }) else {return 0};
    if std::thread::panicking() || name=="seam_table_size" || (!filter.is_empty() && filter!=name) {return 0;}
    if ACTIVE.with_borrow(|stack|stack.contains(id)) { *mode } else { 0 }
}
