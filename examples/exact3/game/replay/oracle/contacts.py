"""Run the extra Rust configuration that supplies the two-contact input case."""
from pathlib import Path
import hashlib
import json
import os
import re
import subprocess
import sys

s = Path(os.environ['S'])
game = s / 'overlay/game'
profile = 'two_contacts'
trace = s / 'contacts.tsv'
result = s / 'contacts.json'

if '--merge' not in sys.argv:
    flags = f'--cfg exact_game_two_contacts --extern grbindings={s}/libgrbindings.rlib -Ldependency={s}'
    cmd = ['cargo', 'test', '--offline', '--locked', '--release', '--lib', '-p', 'exact-game-replay']
    env = dict(os.environ, RUSTFLAGS=flags, RUSTDOCFLAGS=flags, GR_REPLAY_TRACE=str(trace),
               CARGO_TARGET_DIR=str(s / 'contacts-target'))
    proc = subprocess.run(cmd, cwd=game, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (s / 'contacts.txt').write_text(proc.stdout)
    if proc.returncode:
        print(proc.stdout[-2400:])
        raise SystemExit(proc.returncode)
    tests = re.findall(r'^test (.+?) \.\.\. ok$', proc.stdout, re.M)
    assert len(tests) == int(re.search(r'test result: ok. (\d+) passed', proc.stdout)[1])
    extra = next(t for t in tests if 'one_thumb_keeps_' in t)
    seen = {test: set() for test in tests}
    for line in trace.read_text().splitlines():
        test, name = line.split('\t')
        if test in seen and name not in ('gr_fault','gr_length'):
            seen[test].add(name)
    assert {'gr_walk_begin', 'gr_enum_next', 'gr_run'} <= seen[extra], seen[extra]
    result.write_text(json.dumps(dict(cmd=' '.join(cmd), status=proc.returncode,
        flags=flags.replace(str(s), '$S'), source_sha256=hashlib.sha256((s/'gr.lsrk').read_bytes()).hexdigest(),
        runtime=dict(replay_tests={t: sorted(v) for t, v in seen.items()},
            without_observed_export=[t for t,v in seen.items() if not v]))))
    print(profile, len(tests), 'passed', flush=True)

if '--run' not in sys.argv:
    path = (s/'evidence.json')
    data = json.loads(path.read_text())
    answer = json.loads(result.read_text())
    assert data['passed'] and answer.pop('source_sha256') == data['source_sha256']
    calls = answer.pop('runtime')
    profiles = data['rungs']['3']['integrated']['profiles']
    data['runtime'] = {}
    for name in ('release', 'debug'):
        count = profiles[name]['replay']
        log = (s / (name + '.txt')).read_text()
        tests = re.findall(r'^test (.+?) \.\.\. ok$', log, re.M)[:count]
        assert len(tests) == count
        seen = {}
        for line in (s / (name + '.tsv')).read_text().splitlines():
            thread, export = line.split('\t')
            seen.setdefault(thread, set()).add(export)
        observed = {t: sorted(seen.get(t.removesuffix(' - should panic'), set()) - {'gr_fault','gr_length'})
                    for t in tests}
        data['runtime'][name] = dict(exports=sorted(set.union(*seen.values())),
            replay_tests=observed, without_observed_export=[t for t,v in observed.items() if not v])
    data['runtime'][profile] = calls
    profiles[profile] = {'replay_lib': len(calls['replay_tests'])}
    data['commands'].append(answer)
    from inventory import inventory
    data['inventory'] = inventory(data, Path(os.environ['RUST_TREE']))
    path.write_text(json.dumps(data, indent=2)+'\n')
