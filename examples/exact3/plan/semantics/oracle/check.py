"""Rebuild the K library, independent Rust answers and the scratch adapter."""
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path

src = Path.cwd()
env = os.environ
laser = env['LASER']
rust = Path(env['RUST_TREE'])
target = Path(env['CARGO_TARGET_DIR'])
work = Path(tempfile.mkdtemp(prefix='semantics.', dir=env['TMPDIR']))
print(work, flush=True)
if shutil.which('llvm-ar'):
    (work/'ar').symlink_to(shutil.which('llvm-ar'))
    env['PATH'] = str(work)+':'+env['PATH']
result = dict(exact3_pin='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
              compiler_pin='dc92ac9bdf9c69cb80b57c2959c232341494323a',
              host=platform.platform(), rungs={'1':[], '2':[], '3':[]}, ok=False)

def clean(s):
    for path,token in [(work,'$WORK'),(src,'$SRC'),(rust,'$RUST_TREE'),
                       (target,'$CARGO_TARGET_DIR'),(laser,'$LASER')]:
        s=s.replace(str(path),token)
    return s

def run(rung,*args,cwd=work,reject=False):
    command=clean(shlex.join(list(map(str,args))))
    print(command[:140],flush=True)
    row=dict(command=command,cwd=clean(str(cwd)))
    result['rungs'][str(rung)].append(row)
    proc=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    row['exit']=proc.returncode
    output=proc.stdout
    if bool(proc.returncode)!=reject or (reject and 'FAIL' not in output):
        row['failure']=clean(output[-3000:])
        raise RuntimeError(row['failure'])
    if '--json' in args:
        data=json.loads(output)
        if 'arms' in data:
            assert set(data['arms'])=={'native-o3','native-asan-ubsan','pilot'}
            assert data['passed'] and not data['failed']
            row.update(arms=data['arms'],passed=data['passed'])
        else:
            assert data['verification_mode']=='lean4' and data['lean_certify_ok']
            row.update(approved=data['lean_approved_sites'],residual=len(data['lean_residuals']))
    if reject:
        row['refused']=next(l.strip() for l in output.splitlines() if 'FAIL' in l)
    return output

def join(*names):
    return '\n'.join((src/(n+'.lsrk')).read_text() for n in names)+'\n'

def build(name,code,wasm=False):
    path=name+'.lsrk'
    (work/path).write_text(code)
    run(1,laser,'verify',path,'--lean','--json')
    run(1,laser,'build',path,'--release','--lean','--emit-abi',name+'abi','--static-lib','lib'+name+'.a')
    if wasm:
        run(1,laser,'build',path,'--release','--lean','--target=wasm32','-o',name+'.wasm')

def replay(name,code,tests,edits):
    path=name+'test.lsrk'
    (work/path).write_text(code+tests)
    run(2,laser,'test',path,'--json')
    for i,(old,new) in enumerate(edits):
        assert old in code
        path=name+'mut'+str(i)+'.lsrk'
        (work/path).write_text(code.replace(old,new,1)+tests)
        run(2,laser,'test',path,reject=True)
        result['rungs']['2'][-1]['edit']=[old,new]

def compile_rust(name,*flags):
    release=target/'release'
    deps=sorted(set(p.parent for p in release.rglob('*.rlib')))
    run(2,'rustc','--edition=2021','-Copt-level=3','-Clto=thin','-Ccodegen-units=1','-Cpanic=abort',work/(name+'.rs'),
        '--extern','exact_plan='+str(release/'libexact_plan.rlib'),
        *['-Ldependency='+str(d) for d in deps],*flags,'-o',work/name,cwd=rust)

def main():
    narrow=join('../vendor/base/text','paths')
    build('narrow',narrow,True)
    if sys.argv[1:]==['build']: return
    run(2,'cargo','build','--offline','--locked','--release','-p','exact-plan',cwd=rust)
    tests=(rust/'plan/tests/format.rs').read_text().split('fn font_sources_are_portable_local_relative_paths()')[1].split('///')[0]
    cases=re.findall(r'build\((".*?")\)',tests)+re.findall(r'^        (".*"),$',tests,re.M)
    assert len(cases)==14
    (work/'fixtures.rs').write_text('['+','.join(cases)+']')
    if sys.argv[1:]==["bench"]:
        shutil.copy(src/"oracle/bench.rs",work)
        compile_rust("bench","-L"+str(work),"-lstatic=narrow")
        print(run(2,"./bench"),end="")
        return
    shutil.copy(src/'oracle/paths.rs',work)
    compile_rust('paths')
    vectors=run(2,'./paths')
    result['paths']=vectors.count('pub fn')
    result['paths_sha256']=hashlib.sha256(vectors.encode()).hexdigest()
    replay('paths',narrow,vectors,[('b==37','b==1'),('source.len!=2','source.len!=1')])
    result['ok']=True

try:
    main()
finally:
    if not sys.argv[1:]:
        (src/'evidence.json').write_text(json.dumps(result,indent=2)+'\n')
