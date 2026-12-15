// The pinned build script runs with a recording file system and opaque
// plans. Compiler inputs must equal the corresponding Rust transformations.
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
static INDEX: AtomicUsize = AtomicUsize::new(0);
mod env {
    pub fn var_os(key: &str) -> Option<std::ffi::OsString> {
        assert_eq!(key, "OUT_DIR");
        println!("output");
        Some("".into())
    }
}
mod fs {
    pub fn read_to_string(path: &str) -> Result<String, ()> {
        println!("read {path}");
        Ok(std::fs::read_to_string(path).unwrap())
    }
    pub fn write(path: std::path::PathBuf, data: [usize; 2]) -> Result<(), ()> {
        println!("write {} {} {}", data[0], data[1], path.display());
        Ok(())
    }
}
struct Plan(usize);
impl Plan {
    fn encode(&self) -> [usize; 2] {
        [self.0, 6]
    }
}
mod contract {
    use super::*;
    pub fn compile(s: &str) -> Result<Plan, ()> {
        let i = INDEX.fetch_add(1, Ordering::Relaxed);
        let h = std::fs::read_to_string("../../apps/hello/app.contract").unwrap();
        let r = std::fs::read_to_string("../cost/src/rows.contract").unwrap();
        let inputs = [
            h.clone(),
            sources::press(&h),
            r.clone(),
            sources::scroll(&r),
            sources::parent(&r),
            sources::list(&r, false),
            sources::list(&r, true),
        ];
        assert_eq!(inputs[i], s);
        println!("compile {i}");
        Ok(Plan(i))
    }
    pub fn compile_path(p: &std::path::Path) -> Result<Plan, ()> {
        let i = INDEX.fetch_add(1, Ordering::Relaxed);
        println!("path {i} {}", p.display());
        Ok(Plan(i))
    }
}
mod exact_core_link {
    pub fn emit(p: &super::Plan) -> Result<[usize; 2], ()> {
        println!("emit {}", p.0);
        Ok([p.0, 8])
    }
}
