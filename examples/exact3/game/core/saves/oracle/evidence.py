"""Publish a receipt only after the control, mutants and both Rust suites."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys


def lean(target):
    data = json.loads(Path(target + '.json').read_text())
    assert data['ok'] and data['verification_mode'] == 'lean4' and data['lean_certify_ok']
    approved, total = data['lean_approved_sites'], data['lean_total_sites']
    return dict(approved=approved, residual=total-approved)


def tests(name):
    result = re.search(r'3-arm parity test [^:]+: (\d+)/(\d+) passed', Path(name).read_text())
    assert result and result[1] == result[2] and int(result[1]) > 0
    return int(result[1])


def results(log):
    assert 'FAILED' not in log
    counts = re.findall(r'^test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;',log,re.M)
    assert counts and sum(int(p) for p,_ in counts)
    return dict(passed=sum(int(p) for p,_ in counts),ignored=sum(int(i) for _,i in counts))


def lines(name):
    return Path(name+'.tsv').read_text().splitlines()


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


here = Path(sys.argv[1])
integration = Path(sys.argv[2]) if len(sys.argv)>2 and sys.argv[2]!='--differential' else Path.cwd()
artifacts = ['saves.lsrk','libsaves.a','abi/saves.rs','routes.tsv']
for name in artifacts:
    assert digest(name)==digest(integration/name),name
for name in ['work','heads','cases','cuts','digest','routes','write']:
    assert digest(name+'.tsv')==digest(here/'oracle'/(name+'.tsv')),name
wasm=json.loads(Path('wasm.json').read_text())
assert wasm=={name:len(lines(name)) for name in ['heads','cases','cuts','work']}
seeded=int(Path('seeded').read_text())
assert seeded>0
evidence = dict(
    host=platform.platform(), rustc=subprocess.check_output(['rustc', '--version'], text=True).strip(),
    exact3=Path('exact3').read_text().strip(), compiler=Path('compiler').read_text().strip(),
    laser_sha256=digest(os.environ['LASER']),
    sha256={name:digest(name) for name in artifacts+['saves.wasm','vectors.lsrk']},
    rung1=dict(commands=['laser verify saves.lsrk --lean --target=TARGET --json',
                         'laser build saves.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libsaves.a',
                         'laser build saves.lsrk --release --lean --target=wasm32 -o saves.wasm'],
               native64=lean('native64'), wasm32=lean('wasm32')),
    rung2=dict(commands=['cargo build --offline --locked --release -p exact-game-core -p exact-game-drift',
                         'cargo build --offline --locked -p exact-game-data',
                         'rustc record.rs, routes.rs, work.rs and --test suite.rs as in check.sh',
                         './fixtures --test-threads=1 and cmp all seven tables',
                         'laser test replay.lsrk','node oracle/wasm.mjs','python3 oracle/seeds.py $LASER'],
               fixtures=results(Path('fixtures.log').read_text()),
               tables={n:len(lines(n)) for n in ['heads','cases','cuts','routes','write','digest','work']},
               distinct_inspections=len(set(lines('cases'))),
               passed=tests('tests.log'), wasm=wasm, mutations_refused=seeded))
if len(sys.argv)>2 and sys.argv[2]=='--differential':
    Path('differential.json').write_text(json.dumps(evidence, indent=2)+'\n')
    sys.exit(0)

core = (integration/'exact-game-core.log').read_text()
assigned = {}
for path in ['inspect','save/resource_work','save_evolution_017','save_loading']:
    source = Path(os.environ['RUST_TREE'])/'game/core/tests'/(path+'.rs')
    names = re.findall(r'#\[test\]\s+fn (\w+)\(',source.read_text())
    assert names
    for name in names:
        assert re.search(r'^test (?:\w+::)*'+name+r' \.\.\. ok$', core, re.M),name
    assigned[path+'.rs'] = len(names)
assert digest('routes.tsv')==digest(integration/'adoption.tsv')
assert (integration/'extra.log').read_text().count('test result: ok.')==11
evidence['rung3']=dict(commands=['cargo test --offline --locked -p '+p for p in ['exact-game-core','exact-game-drift']]+
                        ['cargo run --offline --locked --quiet -p exact-game-core --example saves_adoption',
                         'cmp adoption.tsv routes.tsv','bash oracle/adapter/extra.sh OUT'],
               bun=(integration/'bun-version').read_text().strip(), core=results(core),
               dependent=results((integration/'exact-game-drift.log').read_text()),
               extra_save_check_files=11,
               extra_save_check=results((integration/'extra.log').read_text()),
               assigned=assigned, adoption_rows=len(lines('routes')),
               scope='Partial source paths only. Typed game hooks, world construction and publication remain Rust.')
(here/'evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
