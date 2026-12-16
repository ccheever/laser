"""Publish a receipt only after the control, mutants and both Rust suites."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
from receipt import tools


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
generated={}
for line in Path('generated.log').read_text().splitlines():
    name,total,ok,err=line.split()
    assert int(total)>=1000000 and int(total)==int(ok)+int(err)
    assert int(ok)>0 and (name in ('write','arrange','description') or int(err)>0)
    generated[name]=dict(inputs=int(total),accepted=int(ok),refused=int(err))
assert set(generated)=={'head','parse','inspect','inspect_capsule','input','write','digest','bindings','content_digest','arrange','description','words','queue','value','unpack','registered','scalar','scalar_bytes','members','events','hooks','loaded','observe','column','wire','typed','convert','fragment','resource','materialize','root','anchors','catalog','select','candidate','stream','emit','arguments','claim','content','prepare'}
standalone=tests('standalone.log')
assert Path('standalone-wasm.log').read_text().strip()==f'standalone Wasm passed {standalone} imported tests'
providers={}
for driver in ('active','scalar','directories','fragments','transforms','graphs','columns','hooks'):
    count=tests(driver+'.test')
    assert Path(driver+'.run').read_text().strip()==f'{driver} Wasm passed {count} imported tests'
    providers[driver]=dict(passed=count,sha256=digest(driver+'_test.lsrk'))
seeded=int(Path('seeded').read_text())
names=Path('seed-names').read_text().splitlines()
assert seeded==len(names)==len(set(names)) and seeded>0
fingerprints=json.loads(Path('tools.json').read_text())
assert fingerprints==tools(), 'compiler or Lean checker changed during this run'
evidence = dict(
    host=platform.platform(), rustc=subprocess.check_output(['rustc', '--version'], text=True).strip(),
    exact3=Path('exact3').read_text().strip(), compiler=Path('compiler').read_text().strip(),
    platform=[platform.system(), platform.machine()],
    laser_sha256=fingerprints['LASER'], lean_sha256=fingerprints['LASER_LEAN_CHECK'],
    sha256={name:digest(name) for name in artifacts+['saves.wasm','vectors.lsrk']},
    rung1=dict(commands=['laser verify saves.lsrk --lean --target=TARGET --json',
                         'laser build saves.lsrk --release --lean --target=native64 --emit-abi abi --static-lib libsaves.a',
                         'laser build saves.lsrk --release --lean --target=wasm32 -o saves.wasm'],
               native64=lean('native64'), wasm32=lean('wasm32')),
    rung2=dict(commands=['cargo build --offline --locked --release -p exact-game-core -p exact-game-drift',
                         'cargo build --offline --locked -p exact-game-data',
                         'rustc record.rs, routes.rs, work.rs and --test suite.rs as in check.sh',
                         './fixtures --test-threads=1 and cmp all seven tables',
                         'rustc generated.rs as in check.sh and ./generated',
                         'bash oracle/imports.sh OUT',
                         'laser test standalone_test.lsrk and node ../shared/wasm.mjs standalone',
                         'laser test replay.lsrk','node oracle/wasm.mjs','python3 oracle/seeds.py $LASER'],
               fixtures=results(Path('fixtures.log').read_text()), generated=generated,
               generator_sha256=digest('generated.rs'),loans_sha256=digest('loans.rs'),declaration_sha256=digest('declaration.rs'),display_sha256=digest('display.rs'),
               tables={n:len(lines(n)) for n in ['heads','cases','cuts','routes','write','digest','work']},
               distinct_inspections=len(set(lines('cases'))),
               shared_imports=providers, imported_native_and_wasm=standalone, imported_sha256=digest('standalone_test.lsrk'),
               passed=tests('tests.log'), wasm=wasm, mutations_refused=seeded,mutation_names=names))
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
assert digest(integration/'handoff_stock.tsv')==digest(integration/'handoff_integrated.tsv')==digest(here/'oracle/handoff.tsv')
assert digest(integration/'probe_stock.tsv')==digest(integration/'probe_integrated.tsv')==digest(here/'oracle/adoption.tsv')
assert digest(integration/'messages.tsv')==digest(integration/'messages_integrated.tsv')==digest(here/'oracle/messages.tsv')
evidence['rung2']['commands'].append('python3 messages.py and laser test messages.lsrk as in adapter/extra.sh')
evidence['rung2']['message_tests']=tests(integration/'messages.log')
extra_files=re.findall(r'^(\w+)$',(integration/'extra.log').read_text(),re.M)
extra_files=[f for f in extra_files if (integration/('extra_'+f)).is_file()]
assert extra_files and len(extra_files)==(integration/'extra.log').read_text().count('test result: ok.')
bypass=json.loads((integration/'bypass.json').read_text())
assert bypass and set(bypass)==set((integration/'entries').read_text().splitlines())
release = [json.loads(line) for line in (integration/'release.jsonl').read_text().splitlines()]
assert release[-1]=={'reason':'build-finished','success':True}
assert any(entry['reason']=='compiler-artifact' and entry['target']['name']=='exact_game_core' and
           not entry['profile']['debug_assertions'] for entry in release)
head_results=json.loads((integration/'head-results.json').read_text())
assert head_results['rows']==len(lines('heads')) and all(head_results['changed'].values())
assert digest(integration/'wide_stock.tsv')==digest(integration/'wide_integrated.tsv')
wide=(integration/'wide_stock.tsv').read_text().splitlines()
assert wide
result_faults=json.loads((integration/'result-faults.json').read_text())
assert len(result_faults)==len(set(result_faults))
assert set(result_faults)==set(bypass)-{'gc_saves_identify'}
assert digest(integration/'published_stock.tsv')==digest(integration/'published_integrated.tsv')==digest(here/'oracle/published.tsv')
assert digest(integration/'decisions_stock.tsv')==digest(integration/'decisions_integrated.tsv')
decisions=json.loads((integration/'decision-results.json').read_text())
assert {'gc_saves_classes','classes_index','classes_slot','classes_name','gc_saves_catalog',
        'catalog_inspect','gc_saves_digest','gc_saves_restore'}<=decisions.keys()
assert 'test save::save_loan_boundaries ... ok' in core
assert digest(integration/'pages_stock.tsv')==digest(integration/'pages_integrated.tsv')
assert digest(integration/'providers_stock.tsv')==digest(integration/'providers_integrated.tsv')
assert len((integration/'providers_stock.tsv').read_text().splitlines())==7
assert digest(integration/'closed_stock.tsv')==digest(integration/'closed_integrated.tsv')
assert len((integration/'closed_stock.tsv').read_text().splitlines())==3
assert (integration/'migration-shape.log').read_text().strip()=='skip refused, replacement refused'
evidence['rung3']=dict(handoff_sha256=digest(integration/"handoff_stock.tsv"),published_sha256=digest(integration/"published_stock.tsv"),decision_results=decisions,decision_sha256=digest(integration/"decisions_stock.tsv"),
               migration_shape_controls=4,result_faults=result_faults,release_checked=release[-1]['success'],head_results=head_results,
               page_sha256=digest(integration/"pages_stock.tsv"),provider_rows=7,provider_sha256=digest(integration/'providers_stock.tsv'),
               closed_rows=3,closed_sha256=digest(integration/"closed_stock.tsv"),
               wide_rows=len(wide),wide_sha256=digest(integration/'wide_stock.tsv'),
               commands=['cargo check --offline --locked --release -p exact-game-core']+['cargo test --offline --locked -p '+p for p in ['exact-game-core','exact-game-drift']]+
                        ['cargo run --offline --locked --quiet -p exact-game-core --example saves_adoption',
                         'cmp adoption.tsv routes.tsv','bash oracle/adapter/extra.sh OUT','python3 oracle/adapter/bypass.py check OUT'],
               bun=(integration/'bun-version').read_text().strip(), core=results(core),
               dependent=results((integration/'exact-game-drift.log').read_text()),
               message_rows=len((integration/'messages.tsv').read_text().splitlines()),
               extra_save_check_files=len(extra_files),bypasses_refused=len(bypass),bypass_cases=bypass,
               extra_save_check=results((integration/'extra.log').read_text()),
               assigned=assigned, registration_and_adoption_rows=len(lines('routes')),
               candidate_results=len((integration/'probe_integrated.tsv').read_text().splitlines()),
               scope='K transfers a detached simulation ticket and report and handles partial save and migration paths. Rust retains typed game hooks, wide section metadata, world construction and publication.')
Path('evidence.json').write_text(json.dumps(evidence, indent=2)+'\n')
