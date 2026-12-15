"""One adapter entry per K export, with a test-only early return fault."""
import re
from pathlib import Path

bindings=Path('abi/bake.rs').read_text()
names=re.findall(r'^pub fn (cli_\w+)\(s: &\[u8\], d: &mut \[u8\](?:, marks: &mut \[u8\], glyphs: &mut \[f32\])?\)',bindings,re.M)
assert names and len(names)==len(set(names))
source = '''#[path="abi/bake.rs"] mod raw;
pub use raw::LaserError;
#[cfg(seed_missing_k)]
pub static SKIP:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
'''
for i,name in enumerate(names,1):
    scratch=',&mut vec![0;s.len()],&mut vec![0.;s.len()]' if name=='cli_layout_text' else ''
    source+=f'''
pub fn {name}(s:&[u8],d:&mut [u8])->Result<i64,LaserError>{{
    #[cfg(seed_missing_k)]
    if SKIP.load(std::sync::atomic::Ordering::Relaxed)=={i} {{return Ok(0);}}
    let n=raw::{name}(s,d{scratch})?;
    #[cfg(seed_missing_k)]
    if SKIP.load(std::sync::atomic::Ordering::Relaxed)=={i+len(names)} && n>0 {{d[0]^=1;}}
    Ok(n)
}}
'''
Path('bridge.rs').write_text(source)
print(*names)
