// Exercise the exact generated entries. Mark only a real K result and
// reject either a missing call or a caller discarding that result.
use contract::{Manifest, native};
use std::sync::atomic::{AtomicUsize,Ordering};
#[path="adapter/words.rs"]
mod transport;
#[allow(dead_code)]
#[path="abi/words.rs"]
mod real;
static CALLED: AtomicUsize=AtomicUsize::new(0);
mod words_abi {
    pub fn cli_native_manifest(mode:u32,s:&[u8],platform:&[u8],rows:&mut[u32],detail:&mut[u8],dst:&mut[u8])->Result<i64,super::real::ffi::LaserError>{
        let count=super::real::cli_native_manifest(mode,s,platform,rows,detail,dst)?;
        assert_eq!(count,1);
        super::CALLED.fetch_or(1<<mode,super::Ordering::SeqCst);
        rows[0]+=1;
        rows[1]-=1;
        Ok(count)
    }
}
use std::path::Path;
#[path="adapter/walk.rs"]
mod walk_transport;
#[allow(dead_code)]
#[path="abi/walk.rs"]
mod walker;
mod walk_abi {
    pub fn cli_app_text(reply:u32,data:&[u8],state:&mut[u32],dst:&mut[u8])->Result<i64,super::walker::ffi::LaserError>{
        let op=super::walker::cli_app_text(reply,data,state,dst)?;
        if op==6 {
            super::CALLED.fetch_or(1<<5,super::Ordering::SeqCst);
            assert_eq!(&dst[..3],b"a-x");
            dst.copy_within(1..4,0);
            state[2]-=1;
        }
        Ok(op)
    }
}
// ENTRIES
fn main() {
    let m=Manifest{json:serde_json::json!({"data":["a-x"],"hatches":["a-x"],"modules":["a-x"]}),..Default::default()};
    let root=std::env::current_dir().unwrap().join("native-bypass-root");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("main.rs"),b"a-x").unwrap();
    // CHECKS
}
