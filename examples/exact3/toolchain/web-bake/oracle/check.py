import tempfile,json,os,sys,re,subprocess,platform,shlex,hashlib
from pathlib import Path
from sources import sections,join as assemble
env=os.environ
root=Path.cwd()
oracle=root/'oracle'
work=Path(env['TMPDIR']).resolve()
rust=Path(env.get('RUST_TREE','.')).resolve()
crate=rust/'toolchain/web-bake'
laser=env['LASER']
mode=sys.argv[1:] or ['check']
evidence=dict(host=platform.system()+' '+platform.machine(),compiler=env['K_PIN'],
              rust_pin=env['EXACT3_PIN'],commands=[],lean={},tests={},mutations=[])
os.chdir(work)

def run(rung,*args,cwd=work,negative=False,extra=None,quiet=False):
    args=list(map(str,args))
    name=shlex.join(args)
    for path,var in [(laser,'LASER'),(work,'WORK'),(root,'SRC'),(rust,'RUST_TREE')]:
        name=name.replace(str(path),'$'+var)
    print(name,flush=True)
    p=subprocess.run(args,cwd=cwd,env={**env,**(extra or {})},stdout=subprocess.PIPE,
                     stderr=subprocess.STDOUT,text=True)
    if (p.returncode!=0)!=negative or (negative and 'FAIL test_' not in p.stdout):
        print(p.stdout[-4000:])
        raise SystemExit('unexpected result '+name)
    if not quiet: print(p.stdout[-400:])
    evidence['commands'].append(dict(rung=rung,command=name,exit=p.returncode))
    return p.stdout

def join(files):
    return assemble(files,root)

def build(unit,body):
    path=unit+'.lsrk'
    Path(path).write_text(body)
    for target,flags in [('native',['--emit-abi','abi','--static-lib','lib'+unit+'.a']),
                         ('wasm32',['--target=wasm32','-o',unit+'.wasm'])]:
        log=run(1,laser,'build',path,'--lean','--release',*flags,quiet=True)
        a,b=map(int,re.search(r'(\d+)/(\d+)',log).groups())
        evidence['lean'][unit+'_'+target]=dict(approved=a,residual=b-a)

def replay(unit,source,faults):
    path=unit+'_test.lsrk'
    Path(path).write_text(source)
    data=json.loads(run(2,laser,'test',path,'--json'))
    assert data['ok'] and data['passed'] and len(data['arms'])==3
    evidence['tests'][unit]=data['passed']
    for old,new in faults:
        assert old in source,old
        Path('mutant.lsrk').write_text(source.replace(old,new,1))
        run(2,laser,'test','mutant.lsrk',negative=True,quiet=True)
        evidence['mutations'].append([unit,old,new])

def libraries():
    log=run(2,'cargo','test','--offline','--locked','--no-run','--message-format=json-render-diagnostics',
            '-p','exact-web-bake',cwd=rust,quiet=True)
    libs={}
    paths=set()
    for line in log.splitlines():
        if not line.startswith('{'): continue
        row=json.loads(line)
        if row.get('reason')!='compiler-artifact': continue
        for f in row['filenames']:
            if f.endswith(('.rlib','.so','.dylib')):
                paths.add(str(Path(f).parent))
                libs[row['target']['name']]=f
    return libs,['-Ldependency='+p for p in sorted(paths)]

def compile_rs(name,source,deps,flags=(),rung=2,extra=None):
    args=['rustc','--edition=2021','-Cstrip=symbols',source,*paths]
    for dep in deps.split():
        args+=['--extern',dep+'='+libs[dep]]
    # Build directories vary across machines. Keep resolved paths out of the receipt.
    Path('link.args').write_text('\n'.join(map(str,args[1:]))+'\n')
    run(rung,'rustc','@link.args',*flags,'-o',name,extra=extra)
    evidence['commands'][-1].update(source=Path(source).name,dependencies=deps)

def vectors(name,*args):
    if name=='publication': data=run(2,'./cli_oracle',quiet=True)
    else: data=run(2,'./vectors',crate/'tests/refusals.rs',*args,quiet=True)
    path=oracle/(name+'.lsrk')
    if mode==['harvest']: path.write_text(data)
    assert data==path.read_text(),name
    evidence.setdefault('vectors',{})[name]=dict(count=data.count('pub fn test_'),sha256=hashlib.sha256(data.encode()).hexdigest())
    return data

run(1,'python3',root/'../../base/refresh.py',root/'vendor/base/006')
core=join(dict.fromkeys(sections['interp']+sections['cli']))
build('wb',core)
build('guest',join(sections['guest']))
run(1,'clang','--target=wasm32-unknown-unknown','-ffreestanding','-ffp-contract=off','-DLASER_FREESTANDING','-Oz','-ffunction-sections','-c','abi/guest.c','-o','guest.o')
if mode==['build']: sys.exit()
evidence['rustc']=run(2,'rustc','--version').strip()
libs,paths=libraries()
env['WB_DIR']=str(work)
env['CARGO_MANIFEST_DIR']=str(crate)
env['CARGO_BIN_EXE_exact-web-bake']=str(work/'bake')
env['CARGO_TARGET_TMPDIR']=str(work)
def adapter():
    Path('constants.rs').write_text(run(3,'node',oracle/'limits.js'))
    compile_rs('libexact_web_bake.rlib',oracle/'adapter/lib.rs','serde',['--crate-name','exact_web_bake','--crate-type','rlib','-L.','-lstatic=wb'],3)
    libs['exact_web_bake']=str(work/'libexact_web_bake.rlib')
    for name,deps in [('refusals','exact_web_bake exact_plan wat wasmparser contract serde_json tempfile'),('cargo_reuse','exact_plan contract serde_json tempfile')]:
        compile_rs(name,crate/('tests/'+name+'.rs'),deps,['--test'],3)
    for f in ['main.rs','selection.rs','guest.rs']:
        source=(oracle/'adapter'/f).read_text()
        if f!='guest.rs':
            original=(crate/'src'/f).read_text()
            blocks=re.findall(r'(?ms)^#\[test\]\nfn .*?^}\n',original)
            assert len(blocks)==original.count('#[test]')
            source+='\n'+'\n'.join(blocks)
        Path(f).write_text(source)
    deps='exact_web_bake exact_static_web exact_plan contract tempfile'
    compile_rs('bake','main.rs',deps,[],3)
    compile_rs('unit','main.rs',deps,['--test'],3)

def integrated():
    for name in ['unit','refusals','cargo_reuse']:
        log=run(3,'./'+name,'--nocapture')
        evidence['tests'][name]=int(re.search(r'test result: ok. (\d+) passed',log).group(1))
    product=tempfile.mkdtemp(dir=work)
    log=run(3,'cargo','test','--offline','--locked','-p','exact-static-web','--lib','--','--ignored','--test-threads=1','rust_app_data','--nocapture',cwd=rust,extra={'EXACT_WEB_BAKE':str(work/'bake'),'EXACT_APP_DATA_PRODUCT':product})
    evidence['tests']['publisher']=int(re.search(r'test result: ok. (\d+) passed',log).group(1))
    assert evidence['tests']['publisher']>=3
if mode==['integrate']:
    adapter()
    integrated()
    sys.exit()
if mode==['adapter']:
    adapter()
    run(3,'./refusals','seeded_module','seeded_preview','--nocapture')
    sys.exit()

if mode==['bench']:
    Path('bench.rs').write_bytes((oracle/'bench.rs').read_bytes())
    compile_rs('bench','bench.rs','exact_web_bake serde_json',['-O','-L.','-lstatic=wb'])
    log=run(2,'./bench')
    (root/'bench.csv').write_text('pair,rust_ns,k_ns,length,rust_buffer,k_buffer\n'+log)
    print(log)
    sys.exit()
compile_rs('vectors',oracle/'vectors.rs','exact_web_bake exact_plan wat serde_json exact_static_web')
tests=join(sections['work'])+join(['oracle/work'])+vectors('counts')
evidence["tests"]["wasm"]=int(run(2,"node",oracle/"wasm.js",oracle/"counts.lsrk"))
replay('work',tests,[('bank[op]+=1','bank[op]+=2'),('WB_VALUE: u64=16777216','WB_VALUE: u64=16777215')])
fmt=join(sections['refusal']+['oracle/format'])+vectors('errors','refusal')
replay('refusal',fmt,[('if present:', 'if not present:'),('fields[2]=1','fields[2]=0')])
vm=join(sections['interp']+['oracle/evaluate'])+vectors('modules','vm')
replay('vm',vm,[('high>WB_TABLE-elements','high>=WB_TABLE-elements'),('if tag==8:', 'if tag==15:'),('return 18','return 0'),('if code==106:', 'if code==107:')])
adapter()
compile_rs('cli_oracle',oracle/'cli.rs','sha2 tempfile contract')
cli=join(sections['cli']+['oracle/cli_cases'])+vectors('publication')
replay('cli',cli,[('if mode==0: return 1','if mode==0: return 2'),('if len>input.len-15','if len>=input.len-15'),('if fallback!=1','if fallback==1'),('if step==6 and packed','if step==5 and packed')])
integrated()
(root/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
