"""Build the common join without publishing into other groups' ledgers."""
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

group = Path.cwd()
root = group.parent
sys.path[:0] = [str(root/'oracle'), str(root/'oracle/adapter')]
import join
import overlay

target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
rust = Path(os.environ['RUST_TREE']).resolve()
work = Path(tempfile.mkdtemp(prefix='passes-join.', dir=target))
os.environ['TMPDIR'] = str(work)
print('Integration logs in', work, flush=True)
commands = []


def run(*cmd, cwd=work, label=None):
    args = list(map(str, cmd))
    proc = subprocess.run(args, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work/(label or f'log{len(commands)}')).write_text(proc.stdout)
    short = ' '.join(args).replace(str(work), '$work').replace(str(target), '$CARGO_TARGET_DIR')
    commands.append(dict(command=short, exit=proc.returncode))
    if proc.returncode:
        sys.exit(short+'\n'+proc.stdout[-3500:])
    return proc.stdout


join.work = work
with (root/'GROUPS.tsv').open() as file:
    layout = list(csv.DictReader(file, delimiter='\t'))
groups = [r['group'] for r in layout]
owned = next(r['paths'].split(',') for r in layout if r['group']=='passes')
with (group/'coverage.csv').open() as file:
    coverage = list(csv.DictReader(file))
assert sorted(owned) == sorted(row['rust_path'] for row in coverage)
for row in coverage:
    assert (rust/row['rust_path']).read_bytes().count(b'\n') == int(row['rust_lines']), row
joined = join.join(groups)
overlay_root, digest = overlay.prepare(run, work, rust, target, join.laser, trace=True)
os.environ['CARGO_TARGET_DIR'] = str(target/'passes-adapter')
game = overlay_root/'game'
cargo = ['cargo', 'test', '--offline', '--locked']
log = run(*cargo, '--no-fail-fast', '-p', 'exact-game-render-core', '-p', 'exact-game-2d',
          '--', '--test-threads=2', '--show-output', cwd=game, label='adapter.log')
packages = {name:dict(passed=0, ignored=0) for name in ['exact_game_render_core', 'exact_game_2d']}
programs = 0
for line in log.splitlines():
    if 'Running unittests' in line or 'Doc-tests ' in line:
        owner = next(name for name in packages if name in line)
    result = re.match(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored', line)
    if result:
        packages[owner]['passed'] += int(result[1])
        packages[owner]['ignored'] += int(result[2])
        programs += 1
assert all(v['passed'] for v in packages.values()) and 'Doc-tests' in log
assert 'NOT RUN:' not in log and 'ADAPTER:' in log, 'native readback unavailable'
cases = {}
for key, count in [('phases::depth_tests', 2), ('passes', 23), ('passes::attachments', 15), ('round3', 8)]:
    cases[key] = re.findall(r'^test '+key+r'::(\w+)(?: - should panic)? \.\.\. ok$', log, re.M)
    assert len(cases[key]) == count, (key, cases[key])
extra = run(*cargo, '-p', 'exact-game-post', '--test', 'suite',
            'cinematic_post::depth_steps_and_bloom_coexist_with_time_and_validate_in_naga',
            '--', '--exact', cwd=game, label='post.log')
assert 'test result: ok. 1 passed' in extra
evidence = group/'evidence.json'
report = json.loads(evidence.read_text())
report['rungs']['3'] = dict(packages=packages, programs=programs, cases=cases, exact_game_post_selected=1,
    archive_sha256=digest, joined_sha256=joined['sha256'], commands=commands,
    native_readbacks=log.count('ADAPTER:'), command='./check.sh')
evidence.write_text(json.dumps(report, indent=2)+'\n')
print(packages, programs, 'programs')
