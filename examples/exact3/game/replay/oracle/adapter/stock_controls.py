"""Reject passing stock Rust runs at each ABI entry used by replay.

Build one stock binary per test target and profile. Share a passing test's
result across the entry substitutions that use that exact test. Keep the
reviewed source boundary as a separate guard against calling K for effect
while returning the stock answer. Neither check replaces answer mutations.
"""
from pathlib import Path
import hashlib
import json
import os
import re
import subprocess


def reviewed(path):
    return hashlib.sha256(path.read_text().encode()).hexdigest()


def verify_sources(src):
    expected = dict(line.split() for line in Path('oracle/reviewed.tsv').read_text().splitlines())
    files = [*src.glob('*.rs'), Path('oracle/adapter/example.rs'), Path('oracle/adapter/bindings.rs')]
    actual = {path.name: reviewed(path) for path in files}
    assert actual == expected, ('review adapter changes', sorted(actual.items() ^ expected.items()))
    return actual


def observed(trace, test, entry):
    thread = 'main' if test == 'example' else test.removesuffix(' - should panic')
    if (thread, entry) not in trace:
        raise AssertionError(('missing result', test, entry))


def trace(path):
    if not path.exists():
        return set()
    return {tuple(line.split('\t')) for line in path.read_text().splitlines()}


def controls(s, r, evidence):
    evidence['reviewed_adapter'] = verify_sources(s/'overlay/game/replay/src')
    required = set(Path('oracle/required-entries.txt').read_text().split())
    chosen = evidence['early_returns']
    assert required <= chosen.keys()
    positive = {profile: trace(s/(profile+'.tsv')) for profile in ('debug','release','example')}
    substitutions = {}
    for entry, test in chosen.items():
        for profile, calls in positive.items():
            try:
                observed(calls, test, entry)
            except AssertionError:
                continue
            substitutions.setdefault(profile, {})[entry] = test
            break
        else:
            raise AssertionError(('no positive control', test, entry))

    rejected = {}
    for profile, entries in substitutions.items():
        log = s/('stock-'+profile+'.tsv')
        log.unlink(missing_ok=True)
        env = dict(os.environ, GR_REPLAY_TRACE=str(log), CARGO_TARGET_DIR=str(s/'stock-target'))
        if profile == 'example':
            cmd = [str(s/'stock')]
        else:
            cmd = ['cargo','test','--offline','--locked','-p','exact-game-replay',
                   '--lib','--test','malformed']
            if profile == 'release':
                cmd.append('--release')
        result = subprocess.run(cmd, cwd=r, env=env, text=True,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        (s/('stock-'+profile+'.txt')).write_text(result.stdout)
        assert result.returncode == 0, result.stdout[-1800:]
        if profile == 'example':
            assert result.stdout == (s/'vectors.txt').read_text()
            passed = {'example'}
        else:
            passed = set(re.findall(r'^test (.+?) \.\.\. ok$', result.stdout, re.M))
        evidence['commands'].append(dict(cmd=' '.join(cmd).replace(str(s),'$S'),
                                         status=result.returncode, stock_control=profile,
                                         passed=len(passed)))
        stock = trace(log)
        for entry, test in entries.items():
            assert test in passed, (profile, test)
            try:
                observed(stock, test, entry)
            except AssertionError as error:
                assert error.args[0] == ('missing result', test, entry)
                rejected[entry] = [profile, test]
            else:
                raise AssertionError(('accepted Rust substitution', entry))
    assert rejected.keys() == chosen.keys()
    evidence['stock_controls'] = rejected
    print('stock substitutions rejected', len(rejected), flush=True)


if __name__ == '__main__':
    scratch = Path(os.environ['S'])
    path = scratch/'evidence.json'
    data = json.loads(path.read_text())
    assert data['passed']
    data['passed'] = False
    path.write_text(json.dumps(data, indent=2)+'\n')
    controls(scratch, Path(os.environ['R']), data)
    data['passed'] = True
    path.write_text(json.dumps(data, indent=2)+'\n')
