"""Rung 3 slice for facts: the pinned Rust tree with snapshot::navigation,
address_check and address_payloads served by the joined K archive, then
the unmodified web test suite and its routes-check dependent. Then R9:
for each address_payloads entry a build that skips K there must fail the
routes-check suite.

Usage: python3 -B oracle/linked.py JOINED_DIR WORK
JOINED_DIR holds libwebjoined.a and webjoined.rs from `./check.sh joined`.
One archive carries every group's K, so no base symbol is linked twice.
"""
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import subprocess
import sys

sys.path.insert(0, str(Path('../oracle').resolve()))
from integration import totals, diagnostics  # noqa: E402

env = os.environ


def patch(tree, work):
    src = tree/'web/src'
    adapter = Path('oracle/adapter')
    snapshot = (src/'snapshot.rs').read_text()
    start = snapshot.index('// Navigation has one transition')
    end = snapshot.index('fn error(', start)
    (src/'snapshot.rs').write_text(snapshot[:start]+(adapter/'navigation.rs').read_text()+snapshot[end:])
    shutil.copyfile(adapter/'address_check.rs', src/'address_check.rs')
    shutil.copyfile(adapter/'address_payloads.rs', src/'address_payloads.rs')
    shutil.copyfile(adapter/'facts_k.rs', src/'facts_k.rs')
    shutil.copyfile('../shared/adapter/plan_view.rs', src/'shared_plan_view.rs')
    lib = src/'lib.rs'
    lib.write_text(lib.read_text()+'\nextern crate web_facts_k;\nmod facts_k;\nmod shared_plan_view;\n')
    build = tree/'web/build.rs'
    build.write_text(build.read_text().replace('fn main() {', '''fn main() {
    println!("cargo:rustc-link-search={}", env!("FACTS_LIB"));
    println!("cargo:rerun-if-changed={}/libweb_facts_k.rlib", env!("FACTS_LIB"));''', 1))


def main():
    joined, work = map(lambda p: Path(p).resolve(), sys.argv[1:3])
    work.mkdir(parents=True, exist_ok=True)
    stage = {'commands': [], 'joined': str(joined)}
    def clean(text):
        for k in ('CARGO_TARGET_DIR', 'RUST_TREE', 'TMPDIR'):
            if env.get(k):
                text = text.replace(env[k], '$'+k)
        return text
    def run(*cmd, **kw):
        label = clean(shlex.join(map(str, cmd)))
        stage['commands'].append(label)
        print(label, flush=True)
        return subprocess.run(cmd, check=True, capture_output=True, text=True, **kw).stdout
    for name in ('libwebjoined.a', 'webjoined.rs'):
        shutil.copyfile(joined/name, work/name)
    trace = work/'calls.tsv'
    trace.write_text('')
    run('rustc', '--edition=2021', '-O', '--crate-type=rlib', '--crate-name', 'web_facts_k',
        '-L', 'native='+str(work), '-l', 'static=webjoined', work/'webjoined.rs',
        '-o', work/'libweb_facts_k.rlib')
    tree = work/'linked'
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(env['RUST_TREE'], tree, symlinks=True, ignore=shutil.ignore_patterns('.git', 'target'))
    (tree/'target').mkdir(exist_ok=True)
    patch(tree, work)
    tmp = work/'tmp'
    tmp.mkdir(exist_ok=True)
    # oracle/tempdir.cjs places node's temporary directories under TMPDIR.
    test_env = dict(env, FACTS_LIB=str(work), FACTS_TRACE=str(trace), CARGO_NET_OFFLINE='true', TMPDIR=str(tmp),
                    NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    runner = [sys.executable, '-B', str(Path('../oracle/offline.py').resolve())] if sys.platform.startswith('linux') else []
    manifest = str(tree/'Cargo.toml')
    meta = json.loads(run('cargo', 'metadata', '--offline', '--locked', '--no-deps', '--format-version=1',
                          '--manifest-path', manifest))
    pkg = next(p for p in meta['packages'] if p['name'] == 'exact-static-web')
    tests = sorted(t['name'] for t in pkg['targets'] if t['test'] and t['kind'] == ['test'])
    batches = [['--lib']]+[[a for n in tests[i:i+6] for a in ('--test', n)] for i in range(0, len(tests), 6)]+[['--doc']]
    for key, package, groups in [('exact-web-routes-check', 'exact-web-routes-check', [[]]),
                                 ('exact-static-web', 'exact-static-web', batches)]:
        log = work/(key+'.log')
        log.write_text('')
        code = 0
        for extra in groups:
            cmd = runner+['cargo', 'test', '--offline', '--locked', '--no-fail-fast', '--manifest-path', manifest, '-p', package]+extra
            stage['commands'].append(clean(shlex.join(cmd)))
            with log.open('a') as out:
                pos = out.tell()
                p = subprocess.run(cmd, env=test_env, stdout=out, stderr=subprocess.STDOUT)
            code = code or p.returncode
            print(key, totals(log.read_bytes()[pos:].decode()), p.returncode, flush=True)
        text = log.read_text()
        stage[key] = dict(totals(text), exit=code)
        if code:
            stage[key]['output'] = diagnostics('linked-'+key, text, clean)
        stage[key]['failed_tests'] = sorted(set(re.findall(r'(?m)^test (\S+) \.\.\. FAILED', text)))
    # R9: skip K at one entry at a time; the dependent suite must fail.
    stage['bypass'] = {}
    for entry in ('credential', 'control', 'seeds', 'attach'):
        log = work/f'bypass-{entry}.log'
        cmd = runner+['cargo', 'test', '--offline', '--locked', '--no-fail-fast', '--manifest-path', manifest,
                      '-p', 'exact-web-routes-check']
        stage['commands'].append(clean(f'FACTS_BYPASS={entry} '+shlex.join(cmd)))
        with log.open('w') as out:
            p = subprocess.run(cmd, env=dict(test_env, FACTS_BYPASS=entry, FACTS_TRACE=os.devnull),
                               stdout=out, stderr=subprocess.STDOUT)
        text = log.read_text()
        failed = sorted(set(re.findall(r'(?m)^test (\S+) \.\.\. FAILED', text)) - set(stage['exact-web-routes-check']['failed_tests']))
        stage['bypass'][entry] = dict(totals(text), exit=p.returncode, newly_failed=failed)
        print('bypass', entry, len(failed), 'new failures', flush=True)
    calls = trace.read_text().splitlines()
    stage['k_calls'] = {name: calls.count(name) for name in sorted(set(calls))}
    (work/'linked.json').write_text(json.dumps(stage, indent=2))
    print(json.dumps({k: v for k, v in stage.items() if k != 'commands'}, indent=1)[:4000])


if __name__ == '__main__':
    main()
