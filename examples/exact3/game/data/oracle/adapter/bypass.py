"""One early-return fault per generated function used by the overlay."""
from pathlib import Path
import os, re, subprocess, sys
d=Path(os.environ['S'])
if sys.argv[1]=='prepare':
    src=(d/'abi/gd.rs').read_text()
    # The environment selection is cached on first use in each client process.
    guard="""
fn gd_guard(name: &str)->bool {
    static BYPASS:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
    if BYPASS.get_or_init(||std::env::var("GD_BYPASS").ok()).as_deref()==Some(name) {
        eprintln!("bypassed {name}");
        return true;
    }
    false
}
"""
    # A second control spoils one function's answer after K computes it:
    # every field of the returned value changes. A client that calls K but
    # keeps Rust's own decision prints the same bytes and is refused below.
    spoil="""
fn gd_spoiled(name: &str)->bool {
    static SPOIL:std::sync::OnceLock<Option<String>>=std::sync::OnceLock::new();
    if SPOIL.get_or_init(||std::env::var("GD_SPOIL").ok()).as_deref()==Some(name) {
        eprintln!("spoiled {name}");
        return true;
    }
    false
}
pub trait GdSpoil { fn gd_spoil(self)->Self; }
impl GdSpoil for bool { fn gd_spoil(self)->Self { !self } }
impl GdSpoil for u32 { fn gd_spoil(self)->Self { self^1 } }
impl GdSpoil for u64 { fn gd_spoil(self)->Self { self^1 } }
impl GdSpoil for i32 { fn gd_spoil(self)->Self { self^1 } }
impl GdSpoil for i64 { fn gd_spoil(self)->Self { self^1 } }
"""
    for name,body in re.findall(r'(?ms)^pub struct (GD\w+) \{\n(.*?)^\}',src):
        fields=re.findall(r'pub (\w+):',body)
        spoil+='impl GdSpoil for '+name+' { fn gd_spoil(mut self)->Self { '+' '.join(f'self.{f}=self.{f}.gd_spoil();' for f in fields)+' self } }\n'
    src=src.replace('pub mod ffi {','pub mod ffi {'+guard+spoil)
    src=re.sub(r'(?m)^pub fn (gd_\w+)\(.*\{\s*$', lambda m:m[0]+'\n    if gd_guard("'+m[1]+'") { return Err(LaserError::ContractViolation); }',src)
    parts=re.split(r'(?m)^(?=pub fn gd_)',src)
    for i,part in enumerate(parts):
        m=re.match(r'pub fn (gd_\w+)\(',part)
        if m:
            end=part.index('\n}\n')
            assert part[:end].count('Ok(out_ret)')==1, m[1]
            parts[i]=part[:end].replace('Ok(out_ret)','Ok(if gd_spoiled("'+m[1]+'") { out_ret.gd_spoil() } else { out_ret })')+part[end:]
    src=''.join(parts)
    (d/'guarded.rs').write_text(src)
    sys.exit()
expected=subprocess.check_output([d/'original-probe'])
client=d/'adapter-probe'
actual=subprocess.check_output([client])
if expected!=actual:sys.exit(f'client discrepancy {expected!r} {actual!r}')
root=d/'overlay/game/data/src'
symbols=sorted(set(re.findall(r'\b(?:k|gd_ffi)::(gd_\w+)\(', '\n'.join(p.read_text() for p in root.glob('*.rs')))))
required=set(Path(__file__).with_name('required.txt').read_text().split())
if not symbols or required != set(symbols):
    sys.exit(f'changed adapter calls {required.symmetric_difference(symbols)}')
missed=[]
for symbol in symbols:
    out=subprocess.run([client],env=dict(os.environ,GD_BYPASS=symbol),capture_output=True)
    if not out.returncode or ('bypassed '+symbol).encode() not in out.stderr:
        missed.append(symbol)
    else: print('refused bypass',symbol)
if missed:sys.exit(f'untested adapter calls: {missed}')
# Each answer K returns must reach the client: spoiling it changes what
# the client prints or makes it fail. This refuses an adapter that calls
# K and then returns its own result.
unused=[]
for symbol in symbols:
    out=subprocess.run([client],env=dict(os.environ,GD_SPOIL=symbol),capture_output=True)
    if ('spoiled '+symbol).encode() not in out.stderr:
        unused.append(symbol)
    elif out.returncode==0 and out.stdout==expected:
        unused.append(symbol)
    else: print('refused spoil',symbol)
if unused:sys.exit(f'adapter answers not consumed by the probe: {unused}')
