"""Observe calls through a test-only copy of the generated bindings."""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

crate = sys.argv[1]
abi = Path(os.environ['K_ABI'])
src = Path(os.environ['src']) / 'oracle'
out = Path('reach')
out.mkdir(exist_ok=True)
bindings = (abi / (crate+'.rs')).read_text()
instrumented, total = re.subn(
    r'^pub fn ('+crate+r'_\w+)\(.*\) -> Result<.*> \{$',
    r'\g<0>\n    crate::CALLS.lock().unwrap().push("\1");', bindings, flags=re.M)
assert total > 0
(out/'trace.rs').write_text(instrumented + '''
static CALLS: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
pub fn take_calls() -> Vec<&'static str> { std::mem::take(&mut *CALLS.lock().unwrap()) }
''')
name = 'laser_'+crate
subprocess.run(['rustc', '--edition', '2021', '-O', '--crate-type', 'rlib',
                '--crate-name', name, 'reach/trace.rs', '-Lnative='+str(abi),
                '-lstatic='+crate, '--out-dir', out], check=True)
shutil.copytree(src/'adapter', 'src/adapter', dirs_exist_ok=True)
shutil.copyfile(src/'reach.rs', 'src/bin/reach.rs')
subprocess.run(['cargo','rustc','--offline','--locked','--release','--bin','reach',
                '--','--extern', f'{name}=reach/lib{name}.rlib'], check=True)
exe = Path(os.environ['CARGO_TARGET_DIR'])/'release/reach'
subprocess.run([exe], check=True)
bad = subprocess.run([exe, 'stock'], capture_output=True, text=True)
assert bad.returncode != 0 and 'adapter skipped K' in bad.stderr, bad
print('Stock substitution returned the same value and failed the call trace')
