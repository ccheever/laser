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
        cfg = ['--cfg', 'gr_overlay'] if name == 'overlay' else []
        run(*args, *cfg, '--crate-name', name, '--crate-type=rlib', probe/'lib.rs', '-o', lib, cwd=r)
        libraries.extend(['--extern',f'{name}={lib}'])
    run(*args, *libraries, s/'generated.rs', '-o', s/'generated', cwd=r)
    run(s/'generated','text-result')
    evidence['text_answer_controls']=[]
    for entry in ('gr_text_update','gr_finish_line','gr_scalar_write'):
        env=dict(os.environ, GR_FORCE_TEXT=entry)
        env.pop('GR_REPLAY_TRACE',None)
        p=subprocess.run([s/'generated','text-result'],cwd=r,env=env,text=True,
                         stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        assert p.returncode and f'forced {entry}' in p.stdout and 'assertion' in p.stdout, p.stdout[-1000:]
        evidence['text_answer_controls'].append(entry)
    evidence['rust_bypasses'] = []
    for caller in ('hex','name','unhex','unname'):
        output=run(s/'generated',caller,negative=True)
        assert f'missing K call in {caller}' in output, output[-1000:]
        evidence['rust_bypasses'].append(caller)
    trace = s/'generated.tsv'
    os.environ['GR_REPLAY_TRACE'] = str(trace)
    evidence['generated'] = run(s/'generated').strip()
    called = {line.split('\t')[1] for line in trace.read_text().splitlines()}
    assert {'gr_next', 'gr_part_rows', 'gr_line', 'gr_text_span', 'gr_part', 'gr_payload', 'gr_saved', 'gr_pack_event'} <= called
    evidence['generated_exports'] = sorted(called)
    print(evidence['generated'], flush=True)
    from adapter.plus import check_plus
    check_plus(s, r, run, deps, evidence)


def skipped(s, replay, evidence):
    # Pick one actually passing test for each observed ABI entry. Run just
    # that test in a fresh process whose binding returns before calling K.
    cases = {}
    equality = None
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
                    args = [path, '--exact', test, '--nocapture']
                    cases.setdefault(name, (test, args))
                    if name == 'gr_frames_equal' and test.endswith('::equal_save_difference_contains_only_changed_player_frames'):
                        equality = args
    assert cases.keys() == observed, observed - cases.keys()
    # Changing a successful answer must alter the original acceptance test.
    # An unwrap of a skipped call alone does not establish that dependency.
    assert equality is not None
    evidence['frame_answer_controls'] = {}
    for answer in ('true', 'false'):
        env = dict(os.environ, GR_FORCE_EQUAL=answer)
        env.pop('GR_REPLAY_TRACE', None)
        p = subprocess.run(equality, cwd=replay, env=env, text=True,
                           stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        assert p.returncode and f'forced gr_frames_equal={answer}' in p.stdout, p.stdout[-1000:]
        assert 'assertion' in p.stdout and '1 failed' in p.stdout, p.stdout[-1000:]
        evidence['frame_answer_controls'][answer] = equality[2]
    print('frame answer controls rejected', len(evidence['frame_answer_controls']), flush=True)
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
