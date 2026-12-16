"""Common scratch runner for the contract CLI group oracles."""
import csv
import json
import os
from pathlib import Path
import platform
import re
import shlex
import shutil
import subprocess
from audit_gate import run_checked_process
import sys

repo = Path.cwd()
oracle = repo / 'oracle'
rust = Path(os.environ['RUST_TREE']).resolve()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = target / ('cli-'+repo.name)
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
    for path, key in [(laser,'LASER'), (repo,repo.name.upper()), (repo.parent,'CLI'), (rust,'RUST_TREE'), (work,'WORK'),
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
    result = run_checked_process(target,args,cwd=cwd,env={**os.environ, **env}, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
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
    release = {Path(f) for m in messages if m.get('profile',{}).get('opt_level')=='3'
               for f in m.get('filenames',[])}
    for dep in deps:
        artifact = next(f for f in files if f in release and (f.name=='lib'+dep+'.rlib' or
                        (f.name.startswith('lib'+dep+'-') and f.suffix=='.rlib')))
        cmd.extend(['--extern',dep+'='+str(artifact)])
    for directory in sorted({p.parent for p in files}):
        cmd.extend(['-L','dependency='+str(directory)])
    (work / (name+'.args')).write_text('\n'.join(cmd)+'\n')
    run(2,'compile_'+name,['rustc','@'+name+'.args'])


def wasm_replay(root, modules, *, stack_bytes=None):
    """Run the same zero-argument tests in one linked Wasm instance."""
    headers, bodies = [], []
    for module in modules:
        for line in (work / (module+'_test.lsrk')).read_text().splitlines():
            if line.startswith('from '):
                if line not in headers:
                    headers.append(line)
            else:
                bodies.append(line)
    if stack_bytes is not None:
        # The Wasm linker accepts stack sizing only for a single source
        # when the plan codec borrows arenas across its API.
        assert modules==('round',)
        assert all(line.startswith(('from "records.lsrk"', 'from "plan.lsrk"')) for line in headers)
        records=(work/'records.lsrk').read_text()
        plan=(work/'plan.lsrk').read_text()
        assert plan.count('from "records.lsrk"')==1
        headers=[records]+[line.removeprefix("pub ") for line in plan.splitlines() if not line.startswith('from "records.lsrk"')]
    entry = root+'.lsrk'
    (work / entry).write_text('\n'.join(headers+bodies)+'\n')
    names = [re.fullmatch(r'pub fn (test_cli_\w+)\(\) -> bool:', line)[1]
             for line in bodies if line.startswith('pub fn test_')]
    assert len(set(names)) == len(names) > 0
    args = [arg for test in names for arg in ('--wasm-export', 'laser_'+test)]
    if stack_bytes is not None:
        assert stack_bytes>0 and stack_bytes%16==0
        args.append(f'--wasm-ld-arg=-zstack-size={stack_bytes}')
    run(1, 'build_'+root, [laser,'build',entry,'--release','--lean','--target=wasm32',
                           *args,'-o',root+'.wasm'])
    output = run(2, 'wasm_'+root, ['node',repo.parent/'shared/oracle/wasm.js',
                                  root+'.wasm',*names])
    assert output.splitlines() == names
    evidence['rungs']['2'][-1].update(passed=len(names), tests=len(names), target='wasm32')


def audit(module):
    from audit_gate import before_audit
    before_audit()
    directory = work / 'audit'
    directory.mkdir(exist_ok=True)
    for p in work.glob('*.lsrk'):
        shutil.copyfile(p,directory / p.name)
    import samples
    path, output, entry = samples.sample(module,directory,oracle,run,evidence,clean,exits=(0,1))
    sample=re.search(r'(\d+) possible faults, trying (\d+)',output)
    assert sample and int(sample[2])==min(40,int(sample[1])) and int(sample[2])>0
    found = list(csv.DictReader(path.open(),delimiter='\t'))
    refused = sum(r['result']=='refused' for r in found)
    survivors = [r for r in found if r['result']=='SURVIVED']
    entry.update(possible=int(sample[1]), seeded=len(found), refused=refused, survivors=survivors,
                 timeouts=[r for r in found if r['result']=='timeout'])
    with (repo/'mutation-survivors.tsv').open() as stream:
        known = {tuple(r[:4]) for r in list(csv.reader(stream,delimiter='\t'))[1:] if r[4] and r[0]==module+'.lsrk'}
    got = {(r['file'],r['line'],r['was'],r['became']) for r in survivors}
    if known!=got or refused+len(survivors)!=len(found) or len(found)!=int(sample[2]):
        failures.append('audit_'+module)
    else:
        samples.retain(path,entry,evidence)


def finish(main):
    try:
        main()
    except Exception as exc:
        failures.append(clean(str(exc)))
        raise
    finally:
        if pin('compiler-pin','LASER_PIN',Path(laser).resolve().parent)!=evidence['compiler_pin']:
            failures.append('pin changed during check')
        evidence['failed_steps']=failures
        (repo/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
        print('failures',failures)
    if failures:
        raise SystemExit(1)
