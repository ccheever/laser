"""Rebuild SDK request transcripts, K library and host comparisons in scratch."""
import csv
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
import sys

repo = Path.cwd()
oracle = repo / 'oracle'
rust = Path(os.environ['RUST_TREE']).resolve()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = target / 'cli-paths'
work.mkdir(exist_ok=True, parents=True)
laser = os.environ['LASER']
os.environ['TMPDIR'] = str(work)
os.environ['CARGO_MANIFEST_DIR'] = str(rust / 'contract/cli')


def pin(name, variable, checkout):
    if 'KPORT' in os.environ:
        return (Path(os.environ['KPORT']) / name).read_text().strip()
    if variable in os.environ:
        return os.environ[variable]
    return subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=checkout, text=True).strip()


def compiler_pin():
    current = pin('compiler-pin', 'LASER_PIN', Path(laser).resolve().parent)
    if os.environ.get('K_PIN', current) != current:
        raise RuntimeError('compiler updated since starting the shell')
    return current


def clean(value):
    for path, key in [(laser,'LASER'), (repo,'PATHS'), (rust,'RUST_TREE'), (work,'WORK'),
                      (target,'CARGO_TARGET_DIR'),(os.environ['CARGO_TARGET_DIR'],'CARGO_TARGET_DIR')]:
        value = value.replace(str(path), '$'+key)
    return value


evidence = dict(exact3_pin=pin('exact3-pin','EXACT3_PIN',rust), compiler_pin=compiler_pin(),
                host=platform.platform(), rungs={'1':[], '2':[], '3':[]},
                env=dict(CARGO_MANIFEST_DIR='$RUST_TREE/contract/cli', TMPDIR='$WORK'))
failures = []


def run(rung, name, args, cwd=work, exits=(0,), **env):
    print(name, flush=True)
    step = dict(name=name, cwd=clean(str(cwd)), command=clean(shlex.join(map(str,args))))
    if env:
        step['env'] = {k: clean(str(v)) for k,v in env.items()}
    evidence['rungs'][str(rung)].append(step)
    result = subprocess.run(args,cwd=cwd,env={**os.environ, **env}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    (work / (name+'.log')).write_bytes(result.stdout)
    text = result.stdout.decode(errors='replace')
    step['exit'] = result.returncode
    if match := re.search(r'LEAN (?:CHECKED \(.*?ms, )?(\d+)/(\d+)',text):
        step.update(approved=int(match[1]),residual=int(match[2])-int(match[1]))
    if match := re.search(r'(\d+)/(\d+) passed \(Native',text):
        step.update(passed=int(match[1]),tests=int(match[2]))
    if result.returncode not in exits:
        step['error'] = clean(text[-1600:])
        raise RuntimeError(name+': '+step['error'])
    return text


def rustc(driver, name, *args, deps=()):
    # Cargo can put each dependency in a separate directory.
    messages = [json.loads(line) for line in (work/'cargo.log').read_text().splitlines() if line.startswith('{')]
    files = [Path(f) for m in messages if m.get('reason')=='compiler-artifact'
             for f in m['filenames'] if f.endswith(('.rlib','.so','.dylib'))]
    lib = next(f for f in files if f.name=='libcontract.rlib' or
               (f.name.startswith('libcontract-') and f.suffix=='.rlib'))
    cmd = ['--edition=2024', '-O','-C','panic=abort', driver+'.rs','-o',name,
           '--extern','contract='+str(lib), *args]
    for dep in deps:
        artifact = next(f for f in files if f.name=='lib'+dep+'.rlib' or
                        (f.name.startswith('lib'+dep+'-') and f.suffix=='.rlib'))
        cmd.extend(['--extern',dep+'='+str(artifact)])
    for directory in sorted({p.parent for p in files}):
        cmd.extend(['-L','dependency='+str(directory)])
    (work / (name+'.args')).write_text('\n'.join(cmd)+'\n')
    run(2,'compile_'+name,['rustc','@'+name+'.args'])


def audit(module):
    directory = work / 'audit'
    directory.mkdir(exist_ok=True)
    for p in work.glob('*.lsrk'):
        shutil.copyfile(p,directory / p.name)
    path = work / (module+'-audit.tsv')
    path.unlink(missing_ok=True)
    command = ('if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; '
               'exec "$LASER" test '+module+'_test.lsrk')
    run(2,'audit_'+module,['kmutate',module+'.lsrk','--root','.', '--jobs','2',
        '--max','40','--seed','1','--timeout','180','--out',path,'--run',command],
        cwd=directory,exits=(0,1))
    found = list(csv.DictReader(path.open(),delimiter='\t'))
    refused = sum(r['result']=='refused' for r in found)
    survivors = [r for r in found if r['result']=='SURVIVED']
    entry = evidence['rungs']['2'][-1]
    entry.update(seeded=len(found), refused=refused, survivors=survivors,
                 timeouts=[r for r in found if r['result']=='timeout'])
    with (repo/'mutation-survivors.tsv').open() as stream:
        known = {tuple(r[:4]) for r in list(csv.reader(stream,delimiter='\t'))[1:] if r[4] and r[0]==module+'.lsrk'}
    got = {(r['file'],r['line'],r['was'],r['became']) for r in survivors}
    if known!=got or refused+len(survivors)!=len(found) or len(found)!=40:
        failures.append('audit_'+module)


def check_root():
    for name in ['root_cases.rs','root_test.in','root.tsv','replay.py']:
        shutil.copyfile(oracle / name, work / name)
    run(2,'prepare',['python3',oracle/'prepare.py'])
    run(2,'compile_vectors',['rustc','--edition=2024','root_cases.rs','-o','vectors'])
    rows = run(2,'vectors',['./vectors'])
    assert rows==(oracle/'root.tsv').read_text() and rows, 'changed SDK transcripts'
    evidence['rungs']['2'][-1]['cases'] = len(rows.splitlines())
    run(2,'generate',['python3','replay.py'])
    run(2,'replay_root',[laser,'test','root_test.lsrk'])
    assert evidence['rungs']['2'][-1]['passed']==(work/'root_test.lsrk').read_text().count('pub fn test_cli_')
    rustc('root_cases','sweep','--cfg','sweep','-L','native=.','-l','static=root')
    env = dict(EXACT_ROOT=str(work/'root.tsv'))
    run(2,'control',['./sweep','control'],**env)
    for name in ('sdk_root','find_for_executable'):
        text = run(2,'bypass_'+name,['./sweep',name],exits=(7,),**env)
        assert text.strip()=='mismatch '+name
        evidence['rungs']['2'][-1]['refused']=True
    text = run(2,'generated_root',['./sweep'])
    match = re.search(r'seed (\w+) root (\d+) refused (\d+)',text)
    assert match and int(match[2])>=1_000_000 and 0<int(match[3])<int(match[2])
    evidence['rungs']['2'][-1].update(seed=match[1],cases=int(match[2]),refused=int(match[3]))

def check_policy():
    for name in ['policy_cases.rs','policy_test.in','policy.tsv','policy_replay.py','read_cases.rs']:
        shutil.copyfile(oracle / name, work / name)
    shutil.copyfile(oracle/'adapter/workspace_policy.rs',work/'workspace_adapter.rs')
    deps = ('exact_filesystem',)
    rustc('policy_cases','policy_vectors','-A','dead_code',deps=deps)
    rows = run(2,'policy_answers',['./policy_vectors'])
    assert rows==(oracle/'policy.tsv').read_text() and rows, 'changed policy vectors'
    evidence['rungs']['2'][-1]['cases'] = len(rows.splitlines())
    run(2,'generate_policy',['python3','policy_replay.py'])
    run(2,'replay_policy',[laser,'test','workspace_policy_test.lsrk'])
    assert evidence['rungs']['2'][-1]['passed']==(work/'workspace_policy_test.lsrk').read_text().count('pub fn test_cli_')
    rustc('policy_cases','policy_sweep','--cfg','sweep','-A','dead_code','-L','native=.','-l','static=workspace_policy',deps=deps)
    run(2,'control_lexical',['./policy_sweep','control'])
    text = run(2,'bypass_lexical',['./policy_sweep','lexical'],exits=(7,))
    assert text.strip()=='mismatch lexical'
    evidence['rungs']['2'][-1]['refused']=True
    text = run(2,'generated_policy',['./policy_sweep'])
    match = re.search(r'seed (\w+) policy (\d+) errors (\d+) canonicalize (\d+) invalid (\d+)',text)
    assert match and int(match[2])>=1_000_000 and all(int(v)>0 for v in match.groups()[2:])
    evidence['rungs']['2'][-1].update(seed=match[1],cases=int(match[2]),refused=int(match[3]),
                                    canonicalize=int(match[4]),malformed=int(match[5]))
    rustc('read_cases','read_cases','-L','native=.','-l','static=read','-l','static=walk',
          '-l','static=workspace_policy',deps=deps)
    run(2,'control_workspace',['./read_cases','control'])
    for name in (work/'entries.txt').read_text().splitlines():
        text = run(2,'bypass_'+name,['./read_cases',name],exits=(7,))
        assert text.strip()=='mismatch '+name
        evidence['rungs']['2'][-1]['refused']=True
    text = run(2,'workspace',['./read_cases'])
    match = re.search(r'workspace comparisons (\d+)',text)
    assert match and int(match[1])>0
    evidence['rungs']['2'][-1].update(comparisons=int(match[1]))



def check_virtual():
    for name in ['virtual.rs','virtual.tsv','read_test.in','walk_test.in','virtual_replay.py']:
        shutil.copyfile(oracle / name, work / name)
    deps = ('exact_filesystem',)
    rustc('virtual','virtual_vectors',deps=deps)
    rows = run(2,'virtual_answers',['./virtual_vectors'])
    assert rows==(oracle/'virtual.tsv').read_text() and rows, 'changed directory vectors'
    evidence['rungs']['2'][-1]['cases'] = len(rows.splitlines())
    run(2,'generate_virtual',['python3','virtual_replay.py'])
    for name in ('read','walk'):
        path = name+'_test.lsrk'
        run(2,'replay_'+name,[laser,'test',path])
        assert evidence['rungs']['2'][-1]['passed']==(work/path).read_text().count('pub fn test_cli_')
    rustc('virtual','virtual_sweep','--cfg','sweep','-L','native=.','-l','static=read','-l','static=walk',
          '-l','static=workspace_policy',deps=deps)
    text = run(2,'generated_io',['./virtual_sweep'])
    match = re.search(r'seed (\w+) read_walk (\d+) errors (\d+) truncated (\d+) invalid (\d+)',text)
    assert match and int(match[2])>=1_000_000 and all(int(v)>0 for v in match.groups()[2:])
    evidence['rungs']['2'][-1].update(seed=match[1],cases=int(match[2]),refused=int(match[3]),
                                    truncated=int(match[4]),malformed=int(match[5]))


def check_exports():
    for name in ['exports.rs','exports.tsv','exports_test.in','export_replay.py']:
        shutil.copyfile(oracle / name, work / name)
    deps = ('serde_json',)
    rustc('exports','export_vectors','-A','dead_code',deps=deps)
    rows = run(2,'export_answers',['./export_vectors'])
    assert rows==(oracle/'exports.tsv').read_text() and rows, 'changed export vectors'
    evidence['rungs']['2'][-1]['cases'] = len(rows.splitlines())
    run(2,'generate_exports',['python3','export_replay.py'])
    run(2,'replay_exports',[laser,'test','exports_test.lsrk'])
    assert evidence['rungs']['2'][-1]['passed']==(work/'exports_test.lsrk').read_text().count('pub fn test_cli_')
    rustc('exports','export_sweep','--cfg','sweep','-L','native=.','-l','static=exports',deps=deps)
    run(2,'control_exports',['./export_sweep','control'])
    for name in ('export','entry','package_entry','package_subpath','namespace'):
        text = run(2,'bypass_'+name,['./export_sweep',name],exits=(7,))
        assert text.strip()=='mismatch '+name
        evidence['rungs']['2'][-1]['refused']=True
    text = run(2,'generated_exports',['./export_sweep'])
    match = re.search(r'seed (\w+) documents (\d+) values (\d+) missing (\d+) errors (\d+)',text)
    assert match and int(match[3])>=1_000_000 and all(int(v)>0 for v in match.groups()[2:])
    evidence['rungs']['2'][-1].update(seed=match[1],cases=int(match[2]),values=int(match[3]),
                                    missing=int(match[4]),malformed=int(match[5]))


def check_manifest(module):
    driver = 'glob' if module=='glob' else 'manifest_cases'
    files = [driver+'.rs',module+'.tsv',module+'_replay.py']
    if module=='manifest':
        files.append('manifest_test.in')
    for name in files:
        shutil.copyfile(oracle / name, work / name)
    deps = ('serde_json','glob')
    rustc(driver,module+'_vectors',deps=deps)
    rows = run(2,module+'_answers',['./'+module+'_vectors'])
    assert rows==(oracle/(module+'.tsv')).read_text() and rows, 'changed '+module+' vectors'
    evidence['rungs']['2'][-1]['cases'] = len(rows.splitlines())
    run(2,'generate_'+module,['python3',module+'_replay.py'])
    path = module+'_test.lsrk'
    run(2,'replay_'+module,[laser,'test',path])
    assert evidence['rungs']['2'][-1]['passed']==(work/path).read_text().count('pub fn test_cli_')
    rustc(driver,module+'_sweep','--cfg','sweep','-L','native=.','-l','static='+module,deps=deps)
    text = run(2,'generated_'+module,['./'+module+'_sweep'])
    pattern = r'glob (\d+) include (\d+) exclude (\d+)' if module=='glob' else r'manifest (\d+) negative (\d+)'
    match = re.search(r'seed (\w+) '+pattern,text)
    assert match and int(match[2])>=1_000_000 and all(int(v)>0 for v in match.groups()[2:])
    evidence['rungs']['2'][-1].update(seed=match[1],cases=int(match[2]))
    if module=='glob':
        evidence['rungs']['2'][-1].update(include=int(match[3]),exclude=int(match[4]))
    else:
        evidence['rungs']['2'][-1].update(negative=int(match[3]))


def check_resolution():
    for name in ('resolution_cases.rs','resolve_traces.rs','resolution.tsv','resolution_replay.py',
                 'package_test.in','resolve_test.in'):
        shutil.copyfile(oracle / name, work / name)
    deps = ('serde_json','glob','exact_filesystem','exact_module_schema')
    rustc('resolve_traces','resolver_vectors',deps=deps)
    rows = run(2,'resolution_answers',['./resolver_vectors'])
    assert rows==(oracle/'resolution.tsv').read_text() and rows, 'changed resolver transcripts'
    evidence['rungs']['2'][-1]['cases'] = len(rows.splitlines())
    run(2,'generate_resolution',['python3','resolution_replay.py'])
    for module in ('resolve','package'):
        path = module+'_test.lsrk'
        run(2,'replay_'+module,[laser,'test',path])
        assert evidence['rungs']['2'][-1]['passed']==(work/path).read_text().count('pub fn test_cli_')
    rustc('resolution_cases','resolution_cases','-L','native=.','-l','static=package',deps=deps)
    run(2,'control_resolver',['./resolution_cases','control'])
    for name in (work/'resolve_entries.txt').read_text().splitlines():
        text = run(2,'bypass_resolver_'+name,['./resolution_cases',name],exits=(7,))
        assert text.strip()=='mismatch '+name
        evidence['rungs']['2'][-1]['refused']=True
    text = run(2,'resolution_filesystem',['./resolution_cases'])
    match = re.search(r'resolver comparisons (\d+) refused (\d+)',text)
    assert match and 0<int(match[2])<int(match[1])
    evidence['rungs']['2'][-1].update(cases=int(match[1]),refused=int(match[2]))
    rustc('resolve_traces','resolver_sweep','--cfg','sweep','-L','native=.','-l','static=package',deps=deps)
    text = run(2,'generated_resolution',['./resolver_sweep'])
    match = re.search(r'seed (\w+) resolve (\d+) refused (\d+) io (\d+)',text)
    assert match and int(match[2])>=1_000_000 and all(int(v)>0 for v in match.groups()[2:])
    evidence['rungs']['2'][-1].update(seed=match[1],cases=int(match[2]),refused=int(match[3]),io=int(match[4]))


def integrate():
    # A standalone group check uses the same full-suite runner as the
    # aggregate and installs only the paths modules.
    result = subprocess.run(['python3','-u','oracle/check.py','--suites','paths'],cwd=repo.parent)
    if result.returncode:
        failures.append('integration')
    path = target/'contract-check/suites.json'
    data = json.loads(path.read_text())
    assert data['integration_groups']==['paths'] and data['compiler_pin']==evidence['compiler_pin']
    evidence['rungs']['3']=data['rungs']['3']
    for k in ('integration_groups','integration_delta','integration_tmpdir','integration_target'):
        if k in data:
            evidence[k]=data[k]


def main():
    version = run(2,'rustc',['rustc','--version'],cwd=rust).strip()
    evidence['rustc_version']=version
    assert version.split()[1]==re.search(r'channel = "([^"]+)"',(rust/'rust-toolchain.toml').read_text())[1]
    for path in [repo.parent/'shared.lsrk',*repo.glob('*.lsrk'),
                 *(repo.parent / 'vendor/base' / (n+'.lsrk') for n in ('fields','number','text','radix','json','pull'))]:
        shutil.copyfile(path, work/path.name)
    run(2,'cargo',['cargo','build','--offline','--locked','--release','-p','contract','--lib',
                   '--message-format=json'],cwd=rust)
    for module in ('root','workspace_policy','read','walk','exports','glob','manifest','resolve','package'):
        run(1,'verify_'+module,[laser,'verify',module+'.lsrk','--lean'])
        run(1,'build_'+module,[laser,'build',module+'.lsrk','--release','--lean','--emit-abi','abi',
                               '--static-lib','lib'+module+'.a'])
    check_root()
    check_policy()
    check_virtual()
    check_exports()
    check_manifest('glob')
    check_manifest('manifest')
    check_resolution()
    for module in ('root','workspace_policy','read','walk','exports','glob','manifest','resolve','package'):
        audit(module)
    if not sys.argv[1:]:
        integrate()
    elif sys.argv[1:]!=['--group']:
        raise SystemExit('usage: ./check.sh')


try:
    main()
except Exception as exc:
    failures.append(clean(str(exc)))
    raise
finally:
    if compiler_pin()!=evidence['compiler_pin']:
        failures.append('pin changed during check')
    evidence['failed_steps']=failures
    (repo/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print('failures',failures)
if failures:
    raise SystemExit(1)
