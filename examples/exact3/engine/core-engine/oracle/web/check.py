"""Cross-check the K web protocol against the pinned products fixture."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import fcntl

home = Path('oracle/web')
work = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'core-engine/web-products'
rust = Path(os.environ['RUST_TREE']).resolve()
laser = os.environ['LASER']


def capture():
    # Keep the original open and settle operations. Exclude web's auth
    # preflight and its census bookkeeping, outside the engine protocol.
    text = (rust / 'web/src/snapshot.rs').read_text()
    opening = text[text.index('struct MonospacePlatform;'):text.index('#[derive(Default, Deserialize)]')]
    loop = text[text.index('        let mut engine = open_engine(plan, url)'):text.index('        for (id, _) in plan.resources')]
    for marker, observe in [
        ('let work = engine.take_work();', 'batches.push(json!(work.iter().map(|w| (&w.url,&w.method,w.body.len())).collect::<Vec<_>>()));'),
        ('let failed = engine.failed_resources();', '*failures=failed.len();'),
    ]:
        assert loop.count(marker) == 1
        loop = loop.replace(marker, marker + '\n            ' + observe)
    marker = 'if verdict != Verdict::Accepted'
    assert loop.count(marker) == 1
    loop = loop.replace(marker, 'verdicts.push(verdict as u32);\n                ' + marker)
    src = (home / 'capture.rs').read_text().replace('// WEB_OPEN', opening).replace('// WEB_SETTLE', loop)
    tree = work / 'stock'
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(rust, tree, symlinks=True, ignore=shutil.ignore_patterns('.git', 'target', '.lake'))
    examples = tree / 'engine/core-engine/examples'
    examples.mkdir(exist_ok=True)
    (examples / 'ce_web.rs').write_text(src)
    cmd = ['cargo', 'run', '--offline', '--locked', '-p', 'exact-core-engine',
           '--features', 'development', '--example', 'ce_web']
    out = work / 'products.jsonl'
    with out.open('w') as stream, (work / 'cargo.log').open('w') as errors:
        subprocess.run(cmd, check=True, cwd=tree, env=dict(os.environ, CARGO_TARGET_DIR=str(work / 'target')),
                       stdout=stream, stderr=errors)
    return out, ' '.join(cmd)


def words(seq):
    return 'b"' + ''.join('\\x%02x' % byte for n in seq for byte in struct.pack('<I', n)) + '"'


def build(trace):
    cases = list(map(json.loads, trace.read_text().splitlines()))
    strings = {}
    counts = dict(cases=len(cases), delivered=0, published=0, failed=0, missing=0, views=0)
    source = (home / 'products.lsrk').read_text()

    def intern(s):
        return strings.setdefault(s, len(strings) + 1)

    for i, record in enumerate(cases):
        url, case, request, size, batches, verdicts, failed, message, roots, views = record
        stream = []
        for batch in batches:
            stream.append(len(batch))
            for key, method, n in batch:
                stream += [intern(key), int(method == 'GET'), n]
        error = 0
        if message.startswith('Declare a GET snapshot for '):
            error = 2
            counts['missing'] += 1
        elif message.startswith('Snapshot resources failed: '):
            error = 5
            counts['failed'] += 1
        else:
            assert not message and roots and views, record[:8]
            counts['published'] += 1
        assert (case in ('original', 'edited')) == (error == 0)
        counts['delivered'] += len(verdicts)
        counts['views'] += len(views)
        ids = {row[0]: index+1 for index, row in enumerate(views)}
        assert len(ids) == len(views)
        rows = []
        links = [ids[k] for k in roots] + [0] if not error else []
        for key, parent, site, inactive, children in views:
            rows += [ids[parent] if parent is not None else 0, site or 0, int(site is not None), int(inactive)]
            links.extend(ids[k] for k in children)
            links.append(0)
        body = 0 if size is None else i+1
        source += f'\n@export_abi\nfn test_ce_product_{i}() -> bool:\n'
        source += f'\treturn web_product(url:{intern(url)},request:{intern(request)},body:{body},failures:{failed},expected:{error},'
        source += f'batches:{words(stream)},verdicts:{words(verdicts)},rows:{words(rows)},links:{words(links)})\n'
    assert counts['published'] == 8 and counts['failed'] == counts['missing'] == 4
    (work / 'products.lsrk').write_text(source)
    for name in ('types.lsrk', 'shared/shell.lsrk', 'shared/projection_store.lsrk', 'shared/web.lsrk'):
        shutil.copy(name, work)
    return counts


def verify(trace, cmd):
    rustc = subprocess.check_output(['rustc', '--version'], cwd=rust, text=True).strip()
    assert rustc.startswith('rustc 1.100.1 ')
    counts = build(trace)
    tests = [laser, 'test', 'products.lsrk', '--json', '--native-timeout-ms', '3600000']

    def test(negative):
        run = subprocess.run(tests, cwd=work, text=True, capture_output=True)
        (work / ('negative.log' if negative else 'tests.log')).write_text(run.stdout + run.stderr)
        results = json.loads(run.stdout)
        assert [row['status'] for row in results['entries']] == ['complete'], results.get('entries', [])[:1]
        assert run.returncode == int(negative) and results['ok'] != negative
        return results

    results = test(False)
    assert results['passed'] == counts['cases']
    evidence = dict(compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'], exact3=os.environ['EXACT3_PIN'],
                    capture=cmd, rustc=rustc, counts=counts, arms=results['arms'], passed=results['passed'])
    for target in ('native64', 'wasm32'):
        stats = json.loads(subprocess.check_output([laser, 'verify', 'products.lsrk', '--lean',
                                                    '--target=' + target, '--json'], cwd=work))
        assert stats['ok'] and stats['lean_certify_ok'] and stats['verification_mode'] == 'lean4'
        approved = stats['lean_approved_sites']
        evidence[target] = dict(approved=approved, residual=stats['lean_total_sites'] - approved)
    wasm = work / 'products.wasm'
    subprocess.run([laser, 'build', 'products.lsrk', '--lean', '--release', '--target=wasm32', '-o', wasm],
                   cwd=work, check=True, stdout=subprocess.DEVNULL)
    evidence['wasm_tests'] = int(subprocess.check_output(['node', 'oracle/wasm_test.js', wasm]))
    assert evidence['wasm_tests'] == counts['cases']
    path = work / 'web.lsrk'
    src = path.read_text()
    assert src.count('if failures!=0:') == 1
    try:
        path.write_text(src.replace('if failures!=0:', 'if failures==0:'))
        evidence['reversed_resource_failures'] = test(True)['failed']
        assert evidence['reversed_resource_failures'] == counts['failed'] + counts['published']
    finally:
        path.write_text(src)
    assert trace.read_bytes() == (home / trace.name).read_bytes()
    evidence['sha256'] = {name: hashlib.sha256((work / name).read_bytes()).hexdigest()
                          for name in ('products.jsonl', 'products.lsrk', 'types.lsrk',
                                       'shell.lsrk', 'projection_store.lsrk', 'web.lsrk')}
    (home / 'evidence.json').write_text(json.dumps(evidence, indent=2) + '\n')
    print(counts)


if __name__ == '__main__':
    work.mkdir(parents=True, exist_ok=True)
    with (work / 'check.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        verify(*capture())
