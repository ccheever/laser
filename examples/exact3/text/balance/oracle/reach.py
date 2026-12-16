"""Use the real adapter and change only a successful answer in test bindings."""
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
changes = {
    'balance_search': 'if out_ret.status == 1 { out_ret.columns = 0; }',
    'balance_wide': 'if out_ret == 0 { ends[0] -= 1; }',
    'balance_step': 'if out_ret.status == 0 { assert_eq!(ends, [2, 4]); ends[0] = 1; }',
    'typeset_law': 'assert_eq!(out_ret, 0); dst[..11].copy_from_slice(b"changed law"); out_ret = 11;',
    'typeset_prepared': 'out_ret.action = 6; out_ret.reason = 1;',
    'typeset_reply': 'out_ret.action = 5; out_ret.line = 0;',
    'typeset_offer': 'out_ret.action = 6; out_ret.reason = 1;',
    'typeset_receive': 'out_ret.action = 4; out_ret.reason = 1;',
    'typeset_opened': 'out_ret.action = 4; out_ret.reason = 1;',
}
def observe(m):
    fn, body = m.groups()
    if fn in changes:
        hook = '    if *crate::FAULT.lock().unwrap() == "' + fn + '" { ' + changes[fn] + ' }\n'
        assert body.count('    Ok(out_ret)') == 1
        body = body.replace('    Ok(out_ret)', hook + '    Ok(out_ret)')
    return m[0].split('\n',1)[0] + '\n    crate::CALLS.lock().unwrap().push("' + fn + '");\n' + body + '\n}'

instrumented = re.sub(r'^pub fn ('+crate+r'_\w+)\([^\n]*\) -> Result<[^\n]*> \{\n(.*?)\n\}',
                      observe, bindings, flags=re.M|re.S)
(out/'trace.rs').write_text(instrumented + '''
static CALLS: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
static FAULT: std::sync::Mutex<&'static str> = std::sync::Mutex::new("");
pub fn inject(name: &'static str) { *FAULT.lock().unwrap() = name; }
pub fn take_calls() -> Vec<&'static str> { std::mem::take(&mut *CALLS.lock().unwrap()) }
''')
name = 'laser_'+crate
subprocess.run(['rustc', '--edition', '2021', '-O', '--crate-type', 'rlib',
                '--crate-name', name, 'reach/trace.rs', '-Lnative='+str(abi),
                '-lstatic='+crate, '--out-dir', out], check=True)
# Use exactly the sources that Cargo just exercised in the integrated suites.
integrated = Path('integrated/text')/crate/'src'
assert (integrated/'lib.rs').read_bytes().startswith((src/'adapter/lib.rs').read_bytes())
shutil.copytree(integrated, 'src/adapter', dirs_exist_ok=True)
for unit in ('answers.rs', 'reach.rs'):
    shutil.copyfile(src/unit, ('src/bin/' if unit == 'reach.rs' else 'src/') + unit)
exe = Path(os.environ['CARGO_TARGET_DIR'])/'release/reach'
def build(entry):
    subprocess.run(['cargo','rustc','--offline','--locked','--release','--bin','reach',
                    '--','--extern', f'{name}=reach/lib{name}.rlib'],
                   env=dict(os.environ, STOCK_ENTRY=entry), check=True)

build('')
passed = subprocess.check_output([exe], text=True, timeout=30)
print(passed, end='', flush=True)
skip = subprocess.run([exe, 'stock'], capture_output=True, text=True, timeout=30)
assert skip.returncode != 0 and 'adapter skipped K' in skip.stderr, skip
print('Stock substitution returned the same value and failed the call trace')
# Include inherent methods and dynamic dispatch. The public typeset new()
# wraps a foreign Rc and makes no K claim. Its paragraph() is covered.
adapter = (src/'adapter/lib.rs').read_text()
entries = set(re.findall(r'^\s*pub fn (\w+)\(', adapter, re.M))
if crate == 'balance':
    assert re.search(r'^\s*fn poll\(', adapter, re.M)
    entries.add('callback_poll')
else:
    entries.remove('new')
    traits = re.findall(r'pub trait \w+ \{(.*?)\n\}', adapter, re.S)
    for trait in traits:
        entries.update(re.findall(r'fn (\w+)\(', trait))
checked = re.findall(r'^effect (\w+) \w+$', passed, re.M)
assert entries and sorted(entries) == sorted(checked), (entries,checked)
for entry in sorted(entries):
    build(entry)
    bad = subprocess.run([exe], capture_output=True, text=True, timeout=30)
    assert bad.returncode != 0 and 'ignored K answer for '+entry in bad.stderr, bad
    print('refused stock answer', entry, flush=True)
