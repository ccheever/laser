"""Check the optional local Release API without changing the core export set."""
import json,os,re,subprocess,sys
from pathlib import Path
from cli_cases import cli_files,order,program
from cli_reference import reference
from cli_trials import trials
from replay import join
from sweep import digest,stamp

root=Path.cwd()
scratch=Path(os.environ['SCHEMA_SCRATCH'])
work=scratch/'cli-release'
work.mkdir(exist_ok=True)
laser=os.environ['LASER']
source=join(order)
api=Path('shared/local_release.lsrk').read_text()
names=set(re.findall(r'(?m)^pub fn (schema_\w+)\(',api))
assert names
linked=all((Path('../../cli')/f).is_file() for f in cli_files)
assert sys.argv[1:] in ([],['k'],['cli'])
if sys.argv[1:]==['cli']:assert linked,'missing CLI consumer sources'
k=sys.argv[1:]==['k']
log=dict(compiler_pin=os.environ['K_PIN'],joined_sha256=digest(source.encode()),
         cli_consumers=linked,commands=[],bindings=sorted(names))

def run(*args):
    log['commands'].append(' '.join(map(str,args)).replace(laser,'$LASER').replace(str(root),'$SCHEMA_ROOT'))
    p=subprocess.run(args,cwd=work,capture_output=True,text=True)
    if p.returncode:raise RuntimeError((p.stderr+p.stdout)[:2000])
    return p.stdout

if not k:
    log.update(rust_pin=os.environ['EXACT3_PIN'],rustc=run('rustc','--version').strip())
    assert log['rustc'].split()[1]==os.environ['RUSTUP_TOOLCHAIN']
    data=reference(scratch)
    log['commands'].append('cargo run -q --offline --locked -p exact-module-schema --example cli_fixture')
    assert data==Path('oracle/cli-fixtures.jsonl').read_bytes()
    log.update(fresh_fixtures=len(data.splitlines()),fixtures_sha256=digest(data))
src=program(linked)
log['replay_sha256']=digest(src.encode())
tests=re.findall(r'(?m)^pub fn (test_cli_\w+)\(',src)
assert len(tests)==len(set(tests))>0
(work/'library.lsrk').write_text(source)
(work/'inspection.lsrk').write_text(src)
r=json.loads(run(laser,'test','inspection.lsrk','--native-timeout-ms','3600000','--json'))
entry,=r['entries']
assert r['ok'] and not r['entry_errors'] and entry['status']=='complete' and r['passed']==len(tests)
assert set(r['arms'])=={'native-o3','native-asan-ubsan','pilot'}
assert {t['name'] for t in entry['tests'] if t['status']=='passed'}==set(tests)
log.update(arms=r['arms'],passed_per_arm=len(tests),tests=tests)
print('CLI release',len(tests),'tests, linked consumers',linked,flush=True)
run(laser,'build','inspection.lsrk','--target=wasm32','--release','--lean','--wasm-ld-arg','-zstack-size=1048576','-o','inspection.wasm')
assert run('node',root/'oracle/wasm.js','inspection.wasm').strip()==f'Wasm tests {len(tests)}'
log['wasm_passed']=len(tests)
run(laser,'build','library.lsrk','--target=native64','--release','--lean','--emit-abi','.','--static-lib','librelease.a')
assert names<=set(re.findall(r'(?m)^pub fn (schema_\w+)\(',(work/'library.rs').read_text()))
for target in ['native64','wasm32']:
    v=json.loads(run(laser,'verify','library.lsrk','--lean','--target='+target,'--json'))
    assert v['ok'] and v['lean_certify_ok']
    approved=v['lean_approved_sites']
    log[target]=dict(approved=approved,residual=v['lean_total_sites']-approved)
    print(target,log[target],flush=True)
if not k:
    reused,trial=trials(scratch)
    log.update(trial_inputs_sha256=stamp(trial['inputs']),trials_reused=reused,kmutate=trial['refused'])
(scratch/('cli-k.json' if k else 'cli-evidence.json')).write_text(json.dumps(log,indent=2)+'\n')
