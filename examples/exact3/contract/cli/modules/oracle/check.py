"""Rebuild private Rust oracle and replay the recorded rows in three K builds."""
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

here = Path.cwd()
oracle = here / 'oracle'
env = os.environ
rust = Path(env['RUST_TREE']).resolve()
target = Path(env['CARGO_TARGET_DIR']).resolve()
w = target / 'cli-modules'
w.mkdir(exist_ok=True, parents=True)
env['TMPDIR'] = str(w)
laser = env['LASER']
evidence = dict(exact3_pin=env['EXACT3_PIN'], compiler_pin=env['K_PIN'],
                host=platform.platform(), rustc_version=subprocess.check_output(
                    ['rustc','--version'],text=True).strip(), rungs={'1':[], '2':[], '3':[]})
assert evidence['rustc_version'].split()[1] in (rust/'rust-toolchain.toml').read_text()

def clean(s):
    for path, name in [(w,'WORK'),(rust,'RUST_TREE'),(here,'GROUP'),(laser,'LASER'),(target,'CARGO_TARGET_DIR')]:
        s=s.replace(str(path),'$'+name)
    return s

def run(rung, name, args, cwd=w, refuse=False):
    print(name,flush=True)
    p=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (w/(name+'.log')).write_bytes(p.stdout)
    s=p.stdout.decode(errors='replace')
    item=dict(name=name,command=clean(shlex.join(map(str,args))),cwd=clean(str(cwd)),exit=p.returncode)
    evidence['rungs'][str(rung)].append(item)
    if m:=re.search(r'LEAN (?:CHECKED \(.*?ms, )?(\d+)/(\d+)',s):
        item.update(approved=int(m[1]),residual=int(m[2])-int(m[1]))
    if m:=re.search(r'(\d+)/(\d+) passed \(Native',s):
        item.update(passed=int(m[1]),tests=int(m[2]))
    if refuse:
        item['refused']=bool(p.returncode and 'FAIL test_cli_' in s)
    if not (item['refused'] if refuse else p.returncode==0):
        item['error']=clean(s[-1600:])
        print(s[-2500:])
        raise RuntimeError(name)
    return s

def reference():
    log=run(2,'artifacts',['cargo','build','--offline','--locked','--message-format=json','-p','contract','--lib'],rust)
    files=[Path(f) for line in log.splitlines() if line.startswith('{')
           for f in json.loads(line).get('filenames',[]) if f.endswith(('.rlib','.so','.dylib'))]
    args=['--edition=2024','-O','harvest.rs','-o','harvest']
    for lib in ['contract','contract_syntax','exact_kernel_style','serde_json']:
        file=next(f for f in files if f.name.split('-')[0].split('.')[0]=='lib'+lib)
        args.extend(['--extern',lib+'='+str(file)])
    for directory in sorted({p.parent for p in files}):
        args.extend(['-L','dependency='+str(directory)])
    (w/'rust.args').write_text('\n'.join(args)+'\n')
    src=rust/'contract/cli/src'
    for f in ['modules.rs','module_events.rs','shape_schema.rs']:
        shutil.copyfile(src/f,w/f)
    s=(src/'shape_schema.rs').read_text()
    (w/'bounded.txt').write_text(json.loads(re.search(r'contract_syntax::parse\((".*")\)',s)[1]))
    for f in [oracle/'harvest.rs',*sorted((oracle/'adapter').glob('*.rs'))]:
        shutil.copyfile(f,w/f.name)
    run(2,'compile_oracle',['rustc','@rust.args'])
    return run(2,'harvest',['./harvest'])

def lit(h):
    return 'b"'+''.join('\\x%02x'%x for x in bytes.fromhex(h))+'"'

def stage():
    code='\n'.join(Path(f).read_text() for f in Path('sources.txt').read_text().splitlines())
    (w/'modules.lsrk').write_text(code)
    replay=(oracle/'replay.lsrk').read_text()
    cases=list(csv.reader((oracle/'vectors.tsv').open(),delimiter='\t'))
    evidence['vectors']=len(cases)
    for i,(name,a,c,data,text,expected) in enumerate(cases):
        op=['same'].index(name)
        replay+=f'\npub fn test_cli_modules_{name}_{i}() -> bool:\n\treturn cli_m_replay(op: {op}, a: {a}, c: {c}, data: {lit(data)}, text: {lit(text)}, expected: {lit(expected)})\n'
    (w/'tests.lsrk').write_text(code+'\n'+replay)
    return code,replay

def check():
    if sys.argv[1:]!=['k']:
        assert reference()==(oracle/'vectors.tsv').read_text(), 'Rust reference changed'
    code,replay=stage()
    run(1,'verify',[laser,'verify','modules.lsrk','--lean'])
    run(2,'replay',[laser,'test','tests.lsrk'])
    assert evidence['rungs']['2'][-1]['passed']==evidence['vectors']
    for name,before,after in csv.reader((oracle/'faults.tsv').open(),delimiter='\t'):
        assert code.count(before)==1, before
        (w/'fault.lsrk').write_text(code.replace(before,after)+'\n'+replay)
        run(2,'fault_'+name,[laser,'test','fault.lsrk'],refuse=True)

if __name__=='__main__':
    if sys.argv[1:]==['harvest']:
        reference()
    else:
        try:
            check()
        finally:
            if len(sys.argv)==1:
                Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
