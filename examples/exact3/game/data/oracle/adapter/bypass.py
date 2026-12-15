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
    src=src.replace('pub mod ffi {','pub mod ffi {'+guard)
    src=re.sub(r'(?m)^pub fn (gd_\w+)\(.*\{\s*$', lambda m:m[0]+'\n    if gd_guard("'+m[1]+'") { return Err(LaserError::ContractViolation); }',src)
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
