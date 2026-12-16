"""Build an isolated release example with both real Rust and instrumented K."""
from pathlib import Path
from collections import Counter
import json, os, re, shutil, subprocess

s = Path(os.environ['EC_DIR'])
work = Path(os.environ['EC_WORK'])
dst = work/'engine/cost/examples/ec_challenge'
port = dst/'port'
port.mkdir(exist_ok=True, parents=True)
src = s/'adapter/engine/cost/src'

# The regular suites use the untouched generated bindings. For this example
# record a witness only AFTER a native call has actually returned.
bindings = (s/'abi/cost.rs').read_text()
bindings, n = re.subn(r'(let st = unsafe \{ laser_(ec_\w+)\(.*\) \};)',
                      r'\1 crate::returned("\2");', bindings)
assert n and n == len(re.findall(r'pub fn ec_',bindings))
(port/'bindings.rs').write_text(bindings)

# Inject early returns in a disposable copy. Several substitutes compute
# the right answer with Rust, so comparing just the output would miss them.
seeds = {
    'lib': {
        'plain': ('measure', 'Platform::measure(&crate::stock::Font, text, size, width)'),
        'styled': ('measure', 'exact_scene::text::StyledPlatform::measure(&crate::stock::Font, r)'),
        'ceiling': ('ceiling', 'crate::stock::ceiling(count, limit)'),
        'calibration': ('calibration', 'crate::stock::calibration(empty, a, b)'),
        'law': ('law', 'crate::stock::law(ratio, bound, awaited)'),
        'median': ('median', 'crate::stock::median(v)'),
        'same': ('same', 'Ok(())'),
        'cost': ('cost', 'Cost::default()'),
        'summary': ('summary', 'Value::Null'),
    },
    'counter': {'marked': ('marked','(f(), Cost::default(), 0)'),
                'measured': ('measured','(f(), Cost::default())')},
    'resident': {'asked': ('asked','0'), 'waiting': ('waiting','0'),
                 'alloc': ('alloc','std::ptr::null_mut()'),
                 'realloc': ('realloc','ptr'), 'dealloc': ('dealloc','()')},
    'drive': {'rows_plan': ('rows_plan','crate::stock::rows_plan()'),
              'rows_run': ('rows_run','Sample::default()'),
              'run': ('run','Sample::default()'), 'run_with': ('run_with','Sample::default()')},
    'rows': {'positioned': ('positioned_press_laws','Vec::new()')},
}
# Enumerate public adapter functions and trait entries from the actual
# sources. Adding an entry without a negative control breaks the check.
discovered={}
for path in Path('oracle/adapter').glob('*.rs'):
    body=path.read_text()
    functions=re.findall(r'(?m)^\s*(?:pub(?:\(super\))? fn (\w+)|(?:unsafe )?fn (measure|alloc|dealloc|realloc)\b)',body)
    actual=Counter(a or b for a,b in functions)
    assert actual==Counter(f for f,_ in seeds.get(path.stem,{}).values()),(path,actual)
    if actual: discovered[path.name]=sorted(actual.elements())
assert sum(map(len,discovered.values()))==sum(map(len,seeds.values()))
for name, entries in seeds.items():
    body=(src/(name+'.rs')).read_text()
    if name in ('resident','rows'):
        body=body.split('#[test]')[0]
    # Expose test-only helpers for this probe. Keep the instrumented
    # allocator local so recording its events cannot recursively allocate.
    body=(body.replace('extern crate self as exact_engine_cost;', '')
          .replace('include!(env!("EC_BINDINGS"));','include!("bindings.rs");')
          .replace('mod tests;', '').replace('#[cfg(test)]','')
          .replace('mod resident;', 'pub mod resident;').replace('mod counter;', 'pub mod counter;')
          .replace('mod rows;', 'pub mod rows;').replace('mod drive;', 'pub mod drive;')
          .replace('use exact_engine_cost::ffi;', 'use super::ffi;')
          .replace('#[global_allocator]\nstatic RESIDENT:', 'pub static RESIDENT:')
          .replace('pub(super) fn positioned_press_laws','pub fn positioned_press_laws'))
    for key,(function,result) in entries.items():
        found = list(re.finditer(r'\bfn '+function+r'\b[^{]*\{',body))
        assert len(found)==(2 if function=='measure' else 1), (name,function)
        at = found[int(key=='styled')].end()
        body = body[:at]+f'\n    if crate::skip("{key}") {{ return {result}; }}\n'+body[at:]
    (port/('mod.rs' if name=='lib' else name+'.rs')).write_text(body)
for name in ('challenge','generated'):
    shutil.copyfile('oracle/'+name+'.rs',dst/('main.rs' if name=='challenge' else name+'.rs'))
# Replay the original reduction with deterministic measurements. The
# measured calls supply data in the live suite. Here four readings come
# from the generator and the original println! writes to a string.
rows=(Path(os.environ['RUST_TREE'])/'engine/cost/src/rows.rs').read_text()
reduce=rows[rows.index('    let phases ='):].rstrip()
reduce=reduce[:reduce.index('                let mut e = core_engine')]+'''
                let _ = row;
                let [press,take,applier,acknowledge] =
                    std::array::from_fn(|_| input.next().unwrap());
'''+reduce[reduce.index('                for (min, cost)'):]
assert reduce.count('println!(')==1 and reduce.endswith('    facts\n}')
reduce=reduce.replace('println!(', 'writeln!(log,').replace('cost.instructions, cost.ns\n                );',
    'cost.instructions, cost.ns\n                ).unwrap();')
(dst/'press.rs').write_text('''
use std::fmt::Write;
use exact_engine_cost::Cost;
pub fn reference(mut input: impl Iterator<Item=Cost>) -> (String,Vec<(String,f64,f64)>) {
    let mut log=String::new();
'''+reduce.replace('    facts\n}', '    (log,facts)\n}'))

cmd=['cargo','rustc','--offline','--locked','--release','--message-format=json-render-diagnostics',
     '-p','exact-engine-cost','--example','ec_challenge','--','-C','link-arg='+str(s/'cost.o')]
with (s/'challenge-build.log').open('w') as f:
    subprocess.run(cmd,cwd=work,stdout=f,check=True)
events=[json.loads(line) for line in (s/'challenge-build.log').read_text().splitlines() if line.startswith('{')]
binary,=[e['executable'] for e in events if e.get('executable') and e['target']['name']=='ec_challenge']
out=s/'challenge.log'
with out.open('w') as f:
    subprocess.run([binary],cwd=s,stdout=f,check=True)
lines=out.read_text().splitlines()
print('\n'.join(lines))
witnesses=[l.split()[1] for l in lines if l.startswith('refused ')]
skipped=[l.split()[1] for l in lines if l.startswith('not_run ')]
assert sorted(witnesses+skipped)==sorted(k for entries in seeds.values() for k in entries)
assert not skipped or (os.uname().sysname!='Darwin' and set(skipped)=={'run','run_with','rows_run','positioned'})
generated=json.loads(lines[-1])
assert generated['press_reports']==8192
assert set(generated)-{'press_reports'}=={'plain','styled','summary_report','same_frame','name','raw_utf8','work','row_text','phase_cursor','law','calibration','drain','witness','chunked_plain','chunked_styled'}
assert all(n>=1000000 for k,n in generated.items() if k!='press_reports')
(s/'challenge.json').write_text(json.dumps(dict(entries=discovered,refused_bypasses=witnesses,not_run=skipped,generated=generated)))
