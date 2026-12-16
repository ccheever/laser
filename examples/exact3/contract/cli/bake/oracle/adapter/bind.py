"""One adapter entry per K export, with a test-only early return fault."""
import re
from pathlib import Path

bindings=Path('abi/bake.rs').read_text()
names=re.findall(r'^pub fn (cli_\w+)\(s: &\[u8\], d: &mut \[u8\][^)]*\)',bindings,re.M)
assert names and len(names)==len(set(names))
source = '''#[path="abi/bake.rs"] mod raw;
pub use raw::LaserError;
pub fn grow(n:usize) -> usize {
    assert!(n < u32::MAX as usize, "result exceeds one K slice");
    n.saturating_mul(2).min(u32::MAX as usize)
}
#[cfg(seed_missing_k)]
pub static SKIP:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
'''
source+='''
#[cfg(seed_missing_k)]
pub static OBSERVE:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
#[cfg(seed_missing_k)]
pub static RUST:std::sync::Mutex<Vec<u8>>=std::sync::Mutex::new(Vec::new());
#[cfg(seed_missing_k)]
pub static RAW:std::sync::Mutex<Option<(usize,i64,Vec<u8>)>>=std::sync::Mutex::new(None);
'''
for i,name in enumerate(names,1):
    scratch=',&mut vec![0;s.len()],&mut vec![0.;s.len()]' if name=='cli_layout_text' else ''
    if name=='cli_layout_computed':
        scratch=',&mut vec![0;s.len()/40*2],&mut vec![0;s.len()/40*4]'
    if name=='cli_bake_batch':
        scratch=''.join(',&mut vec![0;'+n+']' for n in ('s.len()/32*8','s.len()/4','s.len()/32*2','s.len()/32*2','s.len()/4','s.len()/32','s.len()/32'))
    source+=f'''
pub fn {name}(s:&[u8],d:&mut [u8])->Result<i64,LaserError>{{
    #[cfg(seed_missing_k)]
    if SKIP.load(std::sync::atomic::Ordering::Relaxed)=={i} {{return Ok(0);}}
    let n=raw::{name}(s,d{scratch})?;
    #[cfg(seed_missing_k)]
    if OBSERVE.load(std::sync::atomic::Ordering::Relaxed) {{
        let seed=SKIP.load(std::sync::atomic::Ordering::Relaxed);
        // Give the raw result a distinct byte so an adapter that substitutes
        // the recorded Rust bytes can be detected even on a correct K build.
        if (seed=={i+len(names)} || seed=={i+2*len(names)}) && n>0 {{d[0]^=1;}}
        *RAW.lock().unwrap()=Some(({i-1},n,d.to_vec()));
        if seed=={i+2*len(names)} {{
            d.copy_from_slice(&RUST.lock().unwrap());
            return Ok(d.len() as i64);
        }}
    }}
    Ok(n)
}}
'''
Path('bridge.rs').write_text(source)
print(*names)
