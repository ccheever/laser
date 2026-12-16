"""After the original suite, compare private snapshots and skip each K entry."""
from pathlib import Path
import json
import os
import re
import subprocess

home = Path(__file__).resolve().parents[2]
oracle = home / 'oracle'
out = Path.cwd()
game = out / 'integrated/game'
src = game / 'core/src/read.rs'
original = src.read_text()
abi = Path(os.environ['READ_ABI']).read_text()
names = []
for name in (home / 'join').read_text().splitlines():
    names += re.findall(r'@export_abi\s+pub fn (gc_read_\w+)\(', (home/name).read_text())
assert names and len(names) == len(set(names))

# An early successful return skips the extern call. Use a nonzero value
# for operations where zero already denotes the expected result.
faults = {
    'gc_read_clear': 'GcReadState { first: 1, ..Default::default() }',
    'gc_read_contract': 'capacity',
    'gc_read_finish': '1',
}
for name in names:
    value = faults.get(name, 'Default::default()')
    early = ('\n    if std::env::var("READ_SKIP").as_deref() == Ok("' + name + '") {'
             ' eprintln!("skipped ' + name + '"); return Ok(' + value + '); }')
    abi, n = re.subn(r'pub fn ' + name + r'\([^\n]+\{', lambda m: m[0]+early, abi)
    assert n == 1, name
(out/'probe.rs').write_text(abi)
env = dict(os.environ, READ_ABI=str(out/'probe.rs'), READ_LOG=str(out/'probe.txt'),
           READ_BOUNDARY=str(out/'probe-boundary.txt'))
fixture = (game/'core/src/tests/read_routes.rs').read_text()
fixture += '\n' + (oracle/'boundary.rs').read_text() + '\n' + (oracle/'trace.rs').read_text()
marker = '#[path = "tests/read_routes.rs"]\nmod route_tests;'
assert original.count(marker) == 1
# Store raises the actual refusal. Check the K diagnostic separately
# against that same stock panic so either implementation can fail.
notice = 'let n = k::gc_read_absence(status, &mut bytes).unwrap();'
assert original.count(notice) == 1
watch = 'eprintln!("K refusal: entity {e} {} `{}`", std::str::from_utf8(&bytes[..n as usize]).unwrap(), std::any::type_name::<C>());'
probe = original.replace(notice, notice + '\n' + watch)
expected = [line[len('refused '):].rsplit(' at ', 1)[0]
            for line in (oracle/'boundary.txt').read_text().splitlines() if line.startswith('refused ')]
assert expected
try:
    src.write_text(probe.replace(marker, 'mod route_tests {\n'+fixture+'\n}'))
    built = subprocess.check_output(['cargo', 'test', '--offline', '--locked', '-p',
        'exact-game-core', '--lib', '--no-run', '--message-format=json'], cwd=game, env=env, text=True)
    records = [json.loads(row) for row in built.splitlines()]
    for row in records:
        if row.get('reason') == 'compiler-message':
            print(row['message']['rendered'])
    exe, = [r['executable'] for r in records if r.get('executable') and
            r['target']['name']=='exact_game_core' and r['profile']['test']]
finally:
    src.write_text(original)


def compare(skip):
    for key in ['READ_LOG','READ_BOUNDARY']:
        Path(env[key]).unlink(missing_ok=True)
    p = subprocess.run([exe, '--exact', 'read::route_tests::trace::read_vectors', '--nocapture'],
        env=dict(env, READ_SKIP=skip), cwd=game/'core', text=True, stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT, timeout=120)
    (out/('probe-'+(skip or 'normal')+'.log')).write_text(p.stdout)
    if skip:
        assert 'skipped '+skip in p.stdout, (skip, p.stdout[-500:])
    if p.returncode:
        assert p.returncode == 101 and 'FAILED' in p.stdout, p.stdout[-500:]
        return False
    assert '1 passed' in p.stdout
    diagnostics = re.findall(r'K refusal: (.*)', p.stdout)
    return (diagnostics == expected and
            Path(env['READ_LOG']).read_bytes() == (oracle/'trace.txt').read_bytes() and
            Path(env['READ_BOUNDARY']).read_bytes() == (oracle/'boundary.txt').read_bytes())


assert compare(''), 'integrated private observations diverged'
survived = [name for name in names if compare(name)]
assert not survived, survived
(out/'bypass.json').write_text(json.dumps(names))
print(f'{len(names)} binding bypasses rejected', flush=True)
