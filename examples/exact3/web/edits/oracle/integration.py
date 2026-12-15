"""Test the unmodified suites against the linked web crate and compare failures."""
from pathlib import Path
import json
import os
import platform
import re
import shutil
import subprocess
import sys

from join import root
from stage import stage
from gate import comparison

web = 'exact-static-web'
routes = 'exact-web-routes-check'
scoped = ['--lib', '--', 'paint_edit::', 'tokens::corpus::', '--include-ignored']
cargo = ['cargo', 'test', '--offline', '--locked', '--no-fail-fast', '-p']


def runner():
    if platform.system() == 'Darwin':
        return ['sandbox-exec', '-p', '(version 1)(allow default)(deny network*)']
    return [sys.executable, '-B', str(root.parent/'oracle/offline.py')]


def execute(work, tree, label, package, extra=(), lib=None, target=None):
    env = dict(os.environ, TMPDIR=str(work), RUST_TEST_THREADS='2',
               NODE_OPTIONS='--require="'+str(root.parent/'oracle/tempdir.cjs')+'"')
    if target:
        env.update(CARGO_TARGET_DIR=str(target))
    if lib:
        env.update(RUSTC_WRAPPER=str(root/'oracle/adapter/wrapper.py'), WEB_RLIB=str(lib),
                   RUSTDOCFLAGS='-L dependency='+str(lib.parent)+' --extern web_edits='+str(lib))
    command = runner() + cargo + [package, *extra]
    print(label, ' '.join(command), flush=True)
    path = work/(label+'.log')
    with path.open('w') as f:
        proc = subprocess.run(command, env=env, cwd=tree, stdout=f, stderr=subprocess.STDOUT)
    summary = inspect(path, label, package, extra)
    summary['exit'] = proc.returncode
    print(label, summary['passed'], 'passed', summary['failed'], 'failed', flush=True)
    return summary


def inspect(log, label, package, extra=()):
    text = Path(log).read_text(errors='replace')
    # Some tests print captured Rust child runs. Only the final summary
    # of each Cargo target contributes to its top-level test counts.
    counts = []
    for block in re.split(r'(?m)^ +(?:Running |Doc-tests )', text):
        rows = re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;', block, re.M)
        if rows:
            counts.append(rows[-1])
    if len(counts)!=len(re.findall(r'(?m)^ +(?:Running |Doc-tests )',text)):
        raise RuntimeError(label+' missing test binary summary')
    if not counts:
        raise RuntimeError(label+' did not run tests\n'+text[-1800:])
    passed, failed, ignored = map(sum, zip(*(map(int, row) for row in counts)))
    names = sorted(re.findall(r'^---- (\S+) stdout ----$', text, re.M))
    sites = dict(re.findall(r"^thread '([^']+)' .*?panicked at ([^\n]+):$", text, re.M))
    targets = sorted(set(re.findall(r'-p '+package+r' (--lib|--test [\w-]+)' + chr(96), text)))
    result = dict(command=' '.join(cargo+[package, *extra]), binaries=len(counts),
                  passed=passed, failed=failed, ignored=ignored, targets=targets,
                  failures={name: sites.get(name) for name in names})
    if failed:
        # Keep assertion output with the test name, without build progress or lane paths.
        folder = root/'oracle/failures'
        folder.mkdir(exist_ok=True)
        output = folder/(label+'.txt')
        bodies = re.findall(r'^---- \S+ stdout ----\n.*?(?=^---- \S+ stdout ----$|^failures:$|^test result:|\Z)', text, re.M|re.S)
        report = '\n\n'.join(s.rstrip() for s in bodies)
        for key in ['CARGO_TARGET_DIR','RUST_TREE','HOME']:
            if os.getenv(key):
                report = report.replace(os.environ[key], '$'+key)
        report = re.sub(r"^(thread '[^']+') \(\d+\)", r'\1', report, flags=re.M)
        output.write_text('\n'.join(line.rstrip() for line in report.splitlines()).rstrip()+'\n')
        result['output'] = str(output.relative_to(root))
        if len(targets)!=sum(int(row[1])>0 for row in counts):
            raise RuntimeError(label+' missing failed target')
        if failed != len(names) or len(names)!=len(set(names)):
            raise RuntimeError(label+' has unaccounted failures')
    return result


def control_args(linked):
    return [word for target in linked['targets'] for word in target.split()]+[
        '--', '--exact', *linked['failures']]


def integrate(work, tree, lib):
    dest = stage(tree, work, True)
    original = stage(tree, work, stock=True)
    runs = {}
    runs['linked-scoped'] = execute(work, dest, 'linked-scoped', web, scoped, lib)
    for pkg, key in [(routes, 'routes'), (web, 'web')]:
        label = 'linked-'+key
        runs[label] = execute(work, dest, label, pkg, lib=lib)
    for pkg, key in [(routes, 'routes'), (web, 'web')]:
        linked = runs['linked-'+key]
        if not linked['failed']:
            continue
        args = control_args(linked) if pkg == web else []
        label = 'stock-'+key
        runs[label] = execute(work, original, label, pkg, args, target=Path(os.environ.get('WEB_EDITS_CONTROL_TARGET',work/'control-target')))
        runs[label]['comparison'] = comparison(linked, runs[label])
    return runs


def negative(work, dest):
    from native import link
    from join import joined

    scratch = work/'negative'
    scratch.mkdir(exist_ok=True)
    normal = 'if first==before.len and first==after.len: return 0'
    fault = 'if first!=before.len or first!=after.len: return 0'
    src = joined()
    assert src.count(normal) == 1
    (scratch/'web.lsrk').write_text(src.replace(normal, fault))
    subprocess.run([os.environ['LASER'], 'build', 'web.lsrk', '--release', '--lean',
                    '--emit-abi', 'abi', '--static-lib', 'libweb.a'], cwd=scratch, check=True)
    lib = link(scratch)
    case = 'paint_preparation_visits_only_changed_style_records'
    args = ['--test', 'paint_edits', '--', '--exact', case]
    # Cargo does not include RUSTC_WRAPPER arguments in its freshness test.
    stamp = dest/'web/src/lib.rs'
    stamp.touch()
    try:
        report = execute(work, dest, 'negative-shift', web, args, lib)
    finally:
        stamp.touch()
    if report['failed'] != 1 or case not in report['failures']:
        raise RuntimeError('linked test did not detect disabled K shifts')
    report['fault'] = fault
    return report


def feed_probe(work, dest, lib):
    """Additional private harness after the unmodified Rust tests."""
    tokens = dest/'web/src/tokens.rs'
    original = tokens.read_bytes()
    test = dest/'web/tests/paint_edits/feed_probe.rs'
    shutil.copyfile(root/'oracle/feed.rs', test)
    try:
        with tokens.open('a') as f:
            f.write('\n#[cfg(test)]\n#[path = "../tests/paint_edits/feed_probe.rs"]\nmod feed_probe;\n')
        return execute(work, dest, 'feed-probe', web,
                       ['--lib', '--', '--exact', 'tokens::feed_probe::repeat_feed_shadow'], lib)
    finally:
        tokens.write_bytes(original)
        test.unlink()
