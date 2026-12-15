//! Work state is opaque to Rust. The thread-local loan preserves the
//! dynamic scope of existing callers including nested and unwound imports.
use laser_forma as k;
use serde_json::Value;

thread_local! {
    static STORAGE: std::cell::RefCell<[u64;4]> = const { std::cell::RefCell::new([0;4]) };
}

pub struct Work(());

impl Work {
    pub fn begin(limit: u64) -> Work {
        assert_eq!(STORAGE.with_borrow_mut(|s| k::forma_work_begin(s, limit).unwrap()), 0);
        Work(())
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        assert_eq!(STORAGE.with_borrow_mut(|s| k::forma_work_end(s).unwrap()), 0);
    }
}

/// Measure the closure inside the active import.
pub fn measured<T>(limit: u64, f: impl FnOnce() -> T) -> (T, u64) {
    let _work = Work::begin(limit);
    let before = STORAGE.with_borrow(|s| k::forma_work_left(s).unwrap());
    let result = f();
    let used = STORAGE.with_borrow(|s| k::forma_import_measure_work(s, before).unwrap());
    (result, used)
}

pub(crate) fn spent() -> Option<String> {
    STORAGE.with_borrow(|s| {
        if !k::forma_spent(s).unwrap() {
            return None;
        }
        let mut bytes = [0; 192];
        let n = k::forma_work_message(s, &mut bytes).unwrap() as usize;
        Some(String::from_utf8(bytes[..n].to_vec()).unwrap())
    })
}

fn status(code: u32) -> Result<(), String> {
    match code {
        0 => Ok(()),
        1 => Err(spent().unwrap()),
        _ => panic!("invalid work loan"),
    }
}

pub fn spend(n: u64) -> Result<(), String> {
    status(STORAGE.with_borrow_mut(|s| k::forma_spend(s, n).unwrap()))
}

pub fn size(v: &Value) -> u64 {
    let mut nodes = Vec::new();
    project_json(v, 0, &mut nodes);
    k::forma_size(&nodes, false).unwrap()
}

pub fn copy(v: &Value) -> Result<(), String> {
    let mut nodes = Vec::new();
    project_json(v, 0, &mut nodes);
    status(STORAGE.with_borrow_mut(|s| k::forma_copy_charge(s, &nodes, false).unwrap()))
}

pub fn members(m: &serde_json::Map<String, Value>) -> Result<(), String> {
    let mut nodes = Vec::new();
    project_object(m, 0, &mut nodes);
    status(STORAGE.with_borrow_mut(|s| k::forma_copy_charge(s, &nodes, true).unwrap()))
}

pub(crate) fn tree(tree: serde_json::Map<String, Value>) -> Result<Value, Vec<crate::Diagnostic>> {
    let mut nodes = Vec::new();
    project_object(&tree, 0, &mut nodes);
    let mut err = [0; 14];
    let code = STORAGE.with_borrow_mut(|s| k::forma_tree(s, &nodes, &mut err).unwrap());
    status(code).map_err(|m| {
        assert_eq!(&err[..12], b"forma-export");
        vec![crate::Diagnostic::new("forma-export", m, err[12].into(), err[13].into())]
    })?;
    Ok(Value::Object(tree))
}
