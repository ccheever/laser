"""Count successful ABI returns in the copy linked by the differential driver."""
from pathlib import Path
import os, json, re, shutil, subprocess, sys

d = Path(os.environ['JV_OUT'])
# Keep the expected set independent of the adapter source. Removing a call
# must not also remove the expectation that this entry runs.
entries = ['jv_' + s for s in """
array_index lookup graphql project_source shapes same_shape transfer from_text
copy_tree equal_tree seek member accessible payload borrow strings edit scalar_equal
held session display extent slab open_loan read_loan
""".split()]
src = d / 'adapter-src/js/value/src'
dest = d / 'instrumented'

def prepare():
    dest.mkdir(exist_ok=True)
    for f in src.glob('*.rs'):
        shutil.copyfile(f, dest/f.name)
    text = (src/'k.rs').read_text()
    text = text.replace('pub mod ffi {', 'pub mod ffi { use super::*;')
    declarations = ['use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};',
                    'pub static SKIP: AtomicUsize = AtomicUsize::new(0);']
    counts = []
    for i, name in enumerate(entries, 1):
        start = text.index('pub fn '+name+'(')
        a = text.index('\n',start)
        b = text.index('    Ok(out_ret)',a)
        assert 'laser_'+name+'(' in text[a:b] and 'from_status(st)?' in text[a:b]
        check = f"""
    if SKIP.load(Relaxed) == {i} {{
        eprintln!("skipped {name}");
        return Err(LaserError::Fail(1));
    }}
"""
        declarations.append(f'static C{i}: AtomicUsize = AtomicUsize::new(0);')
        counts.append(f'("{name}", C{i}.load(Relaxed))')
        text = text[:a] + check + text[a:b] + f'    C{i}.fetch_add(1, Relaxed);\n' + text[b:]
    (dest/'k.rs').write_text(text + '\n'.join(declarations) +
        '\npub fn counts() -> Vec<(&\'static str, usize)> { vec![' + ','.join(counts) + '] }\n')
    with (dest/'lib.rs').open('a') as f:
        f.write('\npub use k::{SKIP, counts};\n')
    # Reproduce the auditor's output-equivalent fallback with the pinned
    # original functions. Preserve only the loan used by sibling adapters.
    fallback = d/'return-rust'
    fallback.mkdir(exist_ok=True)
    for f in dest.glob('*.rs'):
        shutil.copyfile(f, fallback/f.name)
    original = (Path(os.environ['RUST_TREE'])/'js/value/src/declared.rs').read_text()
    glue = Path('oracle/adapter/declared.rs').read_text()
    (fallback/'declared.rs').write_text(original.split('#[cfg(test)]')[0] +
        glue[glue.index('fn blob('):glue.index('pub fn pointer')])

def run():
    ref = subprocess.check_output([d/'run_probe'])
    good = subprocess.run([d/'probe-adapter'],capture_output=True)
    if good.returncode or good.stdout != ref:
        sys.exit(f'probe failed {good.stderr!r} adapter {good.stdout!r} Rust {ref!r}')
    counts = dict(line.split() for line in good.stderr.decode().splitlines())
    assert set(counts) == set(entries) and all(int(v)>0 for v in counts.values())
    refused = []
    for i,name in enumerate(entries,1):
        bad = subprocess.run([d/'probe-adapter',str(i)],capture_output=True)
        assert bad.returncode and ('skipped '+name+'\n').encode() in bad.stderr, name
        refused.append(name)
    bad = subprocess.run([d/'probe-rust'],capture_output=True)
    assert bad.stdout == ref and bad.returncode == 3, bad
    missing = [s.split()[0] for s in bad.stderr.decode().splitlines() if s.endswith(' 0')]
    assert set(missing)==set(entries[:4]),missing
    (d/'gate.json').write_text(json.dumps(dict(calls={n:int(v) for n,v in counts.items()},
        early_returns_refused=refused, return_rust_missing=missing),indent=2)+'\n')
    print('Refused',len(refused),'early returns and a byte-identical Rust fallback')

if sys.argv[1]=='prepare':
    prepare()
else:
    run()
