"""Differential parser generation and early returns in the actual ABI calls."""
import os
from pathlib import Path
import re
import subprocess
import shutil


def generated(s, r, src, run, deps, evidence):
    args = ['rustc', '--edition=2021', '-O', '-Coverflow-checks=yes', *deps,
            '--extern', f'grbindings={s}/libgrbindings.rlib', '-L', f'dependency={s}']
    libraries = []
    for name, source in [('reference', r/'src'), ('overlay', src)]:
        probe = s/('probe-'+name)
        shutil.copytree(source,probe)
        with (probe/'lib.rs').open('a') as root:
            root.write('\n'+Path('oracle/adapter/private.rs').read_text())
        lib = s/f'lib{name}.rlib'
        run(*args, '--crate-name', name, '--crate-type=rlib', probe/'lib.rs', '-o', lib, cwd=r)
        libraries.extend(['--extern',f'{name}={lib}'])
    run(*args, *libraries, s/'generated.rs', '-o', s/'generated', cwd=r)
    evidence['rust_bypasses'] = []
    for caller in ('hex','name','unhex','unname'):
        output=run(s/'generated',caller,negative=True)
        assert f'missing K call in {caller}' in output, output[-1000:]
        evidence['rust_bypasses'].append(caller)
    trace = s/'generated.tsv'
    os.environ['GR_REPLAY_TRACE'] = str(trace)
    evidence['generated'] = run(s/'generated').strip()
    called = {line.split('\t')[1] for line in trace.read_text().splitlines()}
    assert {'gr_next', 'gr_line', 'gr_text_span', 'gr_part'} <= called
    evidence['generated_exports'] = sorted(called)
    print(evidence['generated'], flush=True)


def skipped(s, replay, evidence):
    # Pick one actually passing test for each observed ABI entry. Run just
    # that test in a fresh process whose binding returns before calling K.
    cases = {}
    observed = set()
    for profile in ('release', 'debug'):
        log = (s/(profile+'.txt')).read_text()
        trace = (s/(profile+'.tsv')).read_text().splitlines()
        by_name = {}
        for line in trace:
            test, entry = line.split('\t')
            by_name.setdefault(test, set()).add(entry)
            observed.add(entry)
        chunks = re.split(r'^ +Running .*? \((.+)\)$', log, flags=re.M)
        for path, output in zip(chunks[1::2], chunks[2::2]):
            for test in re.findall(r'^test (.+?) \.\.\. ok$', output, re.M):
                for name in by_name.get(test, ()):
                    cases.setdefault(name, (test, [path, '--exact', test, '--nocapture']))
    assert cases.keys() == observed, observed - cases.keys()
    for name in evidence['example_exports']:
        cases[name] = ('example', [s/'example_driver'])
    required = set(Path('oracle/required-entries.txt').read_text().split())
    assert required <= cases.keys(), required - cases.keys()
    rejected = {}
    for name, (test, args) in sorted(cases.items()):
        env = dict(os.environ, GR_SKIP_ENTRY=name)
        env.pop('GR_REPLAY_TRACE', None)
        p = subprocess.run(args, cwd=replay, env=env, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        if not (p.returncode and f'skipped K entry {name}\n' in p.stdout
                and 'Fail(731921)' in p.stdout):
            raise AssertionError((name, test, p.returncode, p.stdout[-1200:]))
        rejected[name] = test
    print('early returns rejected', len(rejected), flush=True)
    evidence['early_returns'] = rejected
