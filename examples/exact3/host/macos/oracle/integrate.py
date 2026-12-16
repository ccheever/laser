"""Build the adapter only in a scratch copy. Never edit the reference tree."""
from pathlib import Path
import os
import re
import shutil
from metadata import metadata
from audit import audit
from faults import instrument, exercised
import subprocess


def replace(path, start, end, text):
    s = path.read_text()
    i = s.index(start)
    j = s.index(end, i + len(start))
    path.write_text(s[:i] + text + s[j:])


def overlay(rust, work):
    root = work.parent / 'integration-tree'
    if root.exists():
        shutil.rmtree(root)
    shutil.copytree(rust, root, symlinks=True, ignore=shutil.ignore_patterns('.git', 'target'))
    crate = root / 'host/macos'
    src = crate / 'src'
    shutil.copyfile('oracle/adapter/build.rs', crate / 'build.rs')
    shutil.copyfile(work / 'abi/mac.rs', src / 'mac.rs')
    shutil.copyfile('oracle/adapter/entry.rs', src / 'adapter.rs')
    replace(src / 'lib.rs', '    pub fn executable_name(', '\n    }',
            '    pub fn executable_name(&self) -> String {\n        crate::adapter::executable(&self.name)')
    with (src / 'lib.rs').open('a') as f:
        print('\nmod adapter;', file=f)
    shutil.copyfile('oracle/adapter/flags.rs', src / 'flags.rs')
    replace(src / 'lib.rs', 'mod links_desktop;', 'pub mod package;', '')
    p=src/'lib.rs'
    p.write_text(p.read_text().replace('pub mod links;', '#[path="k_links.rs"] pub mod links;'))
    (src / 'k_links.rs').write_text(
        'pub use crate::adapter::emit_links;\n'
        'pub(crate) use crate::adapter::emit_with_updates;\n'
    )
    for name in ('reader', 'calls', 'launch'):
        path = src / (name+'.rs')
        path.write_text(path.read_text().split('pub(crate) fn emit(')[0])
    replace(src / 'launch.rs', 'pub(crate) fn validate(', 'pub(crate) fn sources(',
            'pub(crate) use crate::adapter::validate_launch as validate;\n')
    replace(src / 'select.rs', '    pub(crate) fn collects_menu_rows(', '\n}\n',
            '    pub fn segmented_controls(&self) -> bool {\n'
            '        crate::adapter::k::mac_segments(self.tab_strips, self.radio_strips).unwrap()\n    }')
    replace(src / 'select.rs', '    let worker_engine = config.worker_engine', '    let listens =',
            '    let worker_engine = crate::adapter::k::mac_worker(config.worker_engine, release, scroll, '
            'no_std, virtual_lists, config.workspace.is_some()).unwrap();\n')
    metadata(src,replace)
    shutil.copyfile('oracle/adapter/launch_windows.rs',src/'launch_windows.rs')
    shutil.copyfile('oracle/adapter/order.rs',src/'order.rs')
    instrument(src)
    # Keep all test files and inline test modules byte-for-byte.
    for subdir in ('host/macos','cli'):
        for original in (rust/subdir).rglob('*.rs'):
            relative=original.relative_to(rust)
            if 'tests' in relative.parts or original.name.endswith('_tests.rs'):
                assert original.read_bytes()==(root/relative).read_bytes(),relative
    for name in ('package','prebuilt','publish'):
        def test_module(path):
            return path.read_bytes().split(b'#[cfg(test)]\nmod tests {',1)[1]
        assert test_module(rust/'host/macos/src'/(name+'.rs'))==test_module(src/(name+'.rs')),name
    return root


def baseline(rust, scratch):
    return integration(rust, None, scratch)


def integration(rust, work, scratch):
    stock = work is None
    tree = rust if stock else overlay(rust, work)
    env = dict(os.environ, MAC_K_DIR=str(work), TMPDIR=str(Path(os.environ['CARGO_TARGET_DIR']).parent), CARGO_NET_OFFLINE='true', RUST_TEST_THREADS='2')
    if stock: env.pop('MAC_K_DIR')
    results = {}
    for package in ['exact-macos', 'exact-cli']:
        args = ['cargo', 'test', '--offline', '--locked', '--no-fail-fast', '-p', package]
        log = scratch / (('stock-' if stock else '')+package+'.log')
        print('stock' if stock else 'overlay',' '.join(args), flush=True)
        with log.open('w') as f:
            result = subprocess.run(args, cwd=tree, env=env, stdout=f, stderr=subprocess.STDOUT)
        text = log.read_text(errors='replace')
        counts = re.findall(r'test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;', text)
        record = dict(command=' '.join(args), status=result.returncode, suites=len(counts))
        for i, field in enumerate(['passed', 'failed', 'ignored']):
            record[field] = sum(int(c[i]) for c in counts)
        record['failures']=[]
        if result.returncode:
            record['failures'] = re.findall(r'^test (.+) \.\.\. FAILED$', text, re.M)
            record['diagnostics'] = [line.replace(str(tree), '$STOCK' if stock else '$OVERLAY').replace(str(scratch), '$SCRATCH')
                                     for line in text.splitlines() if 'Precondition failed:' in line
                                     or line.startswith(('error:', 'error[', 'assertion failed:', 'push.evolution-refused:'))
                                     or 'The candidate failed the ' in line][:40]
            record['diagnostics']=[line[:400] for line in record['diagnostics']]
        if not stock and package=="exact-macos":
            record["trace"]=audit(rust, work, log)
            record["bypass"]=exercised(work,tree,env,log)
            if record["bypass"]["missing"]:record["status"]=1
        print({k:v for k,v in record.items() if k!='bypass'}, flush=True)
        results[package] = record
    return results


def parity(stock, overlay):
    """Require identical named failures and totals. Never excuse a build error."""
    assert set(stock)==set(overlay)=={'exact-macos','exact-cli'}
    comparison={}
    for package,b in stock.items():
        a=overlay[package]
        def complete(r):
            return (r['suites']>0 and r['passed']>0 and r['failed']==len(r['failures'])
                    and bool(r['status'])==bool(r['failed'])
                    and not any(x.startswith(('error[','error: could not compile','error: process didn'))
                                for x in r.get('diagnostics',[])))
        same=(complete(a) and complete(b) and sorted(a['failures'])==sorted(b['failures'])
              and all(a[k]==b[k] for k in ('suites','passed','ignored','status'))
              and not a.get('bypass',{}).get('missing'))
        comparison[package]=dict(matches=same,stock=b['failures'],overlay=a['failures'])
    print('Stock and overlay comparison',comparison,flush=True)
    return comparison
