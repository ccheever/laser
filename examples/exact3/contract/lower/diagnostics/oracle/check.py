import os, sys, re, platform, hashlib, subprocess, shutil, json
from pathlib import Path
from collections import Counter
from adapter import integrate

here = Path(__file__).resolve().parent
group = here.parent
lower = Path(os.environ.get("CD_LOWER", group.parent))
sys.path.insert(0,str(lower/'oracle'))
import join
env=os.environ
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
work=Path(env['CARGO_TARGET_DIR']).resolve()/'cl_diagnostics'/mode
if mode=='probe':work=work/env.get('CD_TRIAL','trial')
work.mkdir(parents=True,exist_ok=True)
env['TMPDIR']=str(work)
laser=env['LASER']
evidence=dict(compiler=env['K_PIN'],exact3=env['EXACT3_PIN'],host=platform.platform())
commands=[]
def run(tag, cmd, cwd=work, fail=False):
    commands.append(' '.join(str(x).replace(laser,'laser').replace(str(work),'.').replace(str(here),'oracle') for x in cmd))
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (work/(tag+'.log')).write_text(p.stdout)
    if bool(p.returncode)!=fail:
        print(p.stdout[-3000:])
        sys.exit(f'{tag} failed ({p.returncode})')
    return p.stdout

def stage():
    tree=Path(env['RUST_TREE']).resolve()
    ref=work/'rust'
    if ref.exists(): shutil.rmtree(ref)
    shutil.copytree(tree,ref,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    return ref,ref/'contract/lower/src'

cargo=['cargo','test','--offline','--locked','-p','contract-lower']
def harvest():
    ref,src=stage()
    integrate.link(work,ref,src)
    integrate.install(src,test=True)
    test=(src.parent/'tests/authoring_diagnostics.rs').read_text()
    events,fixture=re.search(r'for bad in (\[.*?\]) \{\s+let src = format!\(\s+(".*?")\s+\);',test,re.S).groups()
    path=src/'lint'
    path.mkdir(exist_ok=True)
    (path/'events.rs').write_text(events)
    (path/'fixture.rs').write_text(fixture)
    case=test[test.index('fn compile_err'):].replace('contract_lower::','crate::').replace('contract_syntax::parse(', 'parse_case(')
    case='''
mod authored {
    fn parse_case(src:&str)->Result<contract_syntax::File,contract_syntax::SyntaxError>{
        Ok(super::file(src))
    }
    '''+case+'\n}\n'
    (path/'capture.rs').write_text((here/'harvest.rs').read_text()+case)
    with (src/'lint.rs').open('a') as f:f.write('\n#[cfg(test)] mod capture;\n')
    w=src/'warnings'
    case=re.search(r'clock_warnings_need_room.*?parse\(\s*(".*?"),', (src/'warnings.rs').read_text(),re.S)[1]
    (w/'clock_case.rs').write_text(case)
    shutil.copyfile(here/'warning_cases.rs',w/'capture.rs')
    with (src/'warnings.rs').open('a') as f:f.write('\n#[cfg(test)] mod capture;\n')
    capture=work/'capture.tsv' 
    capture.unlink(missing_ok=True)
    env['CD_CAPTURE']=str(capture)
    env['CD_PROTOCOL']=str(capture)
    log=run('reference',cargo+['--lib','::capture::'],ref)
    assert 'harvest_authoring ... ok' in log
    return ''.join(sorted(set(capture.read_text().splitlines(True))))

def digest(b):return hashlib.sha256(b).hexdigest()
def join_group(path):
    return '\n'.join(join.joined(path/name).expandtabs(2) for name in (path/'sources.txt').read_text().split())
def library():
    newest=sorted((lower.parents[1]/'base/snapshot').glob('[0-9][0-9][0-9]'))[-1]
    for name in ['fields','text','checksum','radix','cursor','number']:
        f=lower/'vendor/base'/(name+'.lsrk')
        assert f.read_bytes()==(newest/f.name).read_bytes(),f
    print('base',newest.name,flush=True)
    shutil.copyfile(lower/'types.lsrk',work/'types.lsrk')
    layout=lower/'warnings_layout'
    paths=[lower/'vendor/num'/(n+'.lsrk') for n in ('records','decimal','lib','writer','utf8','digits','text')]
    paths+=[layout/'vendor/contract/syntax/tree/spelling.lsrk']
    body=[join.library(syntax=True),*(join.joined(p).expandtabs(2) for p in paths),
          join_group(lower/'tags'),join_group(lower/'params'),*(join.joined(layout/name) for name in (layout/'sources.txt').read_text().split() if '/' not in name),
          join_group(group)]
    return join.import_records('\n'.join(body))

def literal(s):return 'b"'+''.join(f'\\x{x:02x}' for x in bytes.fromhex(s))+'"'
def suite(raw):
    t=(here/'tests.lsrk').read_text()
    import struct
    batches=[]
    for i,line in enumerate(raw.splitlines(),1):
        op,d,want=line.split('\t')
        if not batches or len(batches[-1])>16000 or i%48==0:batches.append(bytearray())
        batches[-1].extend(struct.pack('<IIII',int(op),i,len(d)//2,len(want)//2))
        batches[-1].extend(bytes.fromhex(d+want))
    for i,batch in enumerate(batches):
        t+=f'\npub fn test_cl_diagnostics_{i}() -> bool:\n  facets no_gc, fuel\n  return cl_diagnostics_batch({literal(batch.hex())})==0\n'
    return t

vectors=here/'vectors.tsv'
source=library()
(work/'diagnostics.lsrk').write_text(source)
build=[laser,'build','diagnostics.lsrk','--lean','--release','--emit-abi','abi','--static-lib','libdiagnostics.a']
if mode=='probe':
    import probe
    probe.replay(work,here,source,vectors.read_text(),literal,lambda cmd,tag:run(tag,cmd));sys.exit()
if mode!='sample':
    log=run('build',build)
    print(log[-300:],flush=True)
    a,n=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    evidence['rung1']=dict(approved=a,residual=n-a)
if mode=='build':sys.exit()
if mode=='bench':
    import bench
    bench.benchmark(work,run,stage);sys.exit()
if mode=='integration':
    integrate.integration(work,run,stage);sys.exit()
if mode in ('record','check'):
    raw=harvest()
    if mode=='record':
        vectors.write_text(raw)
        sys.exit()
    assert vectors.read_text()==raw,'Rust vector drift'
else:raw=vectors.read_text()
tests=suite(raw)
(work/'tests.lsrk').write_text(source+'\n'+tests)
test=[laser,'test','tests.lsrk','--pilot-fuel','200000000']
log=run('tests',test)
passed,total=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
assert passed==total>0 and '3-arm parity' in log
print(log[-300:],flush=True)
if mode=='sample':sys.exit()
names=re.findall(r'pub fn (test_cl_\w+)',tests)
(work/'wasm.lsrk').write_text(source+'\n'+tests.replace('pub fn test_', '@export_abi\npub fn test_'))
wasm=[laser,'build','wasm.lsrk','--release','--lean','--target=wasm32',*[item for name in names for item in ('--wasm-export','laser_'+name)]]
wa,wt=map(int,re.search(r'LEAN (\d+)/(\d+)',run('wasm',wasm)).groups())
print(run('node',['node',here/'wasm.js',str(total)]))
evidence['rung1'].update(wasm_approved=wa,wasm_residual=wt-wa)
if mode=='k':sys.exit()
mutated=source.replace('a handler is named','a handlex is named')
assert mutated!=source
(work/'mutant.lsrk').write_text(mutated+'\n'+tests)
fault=run('mutation',[laser,'test','mutant.lsrk'],fail=True)
assert 'test_cl_diagnostics_' in fault
evidence.update(rust=run('rustc',['rustc','--version']).strip(),compiler_sha256=digest(Path(laser).read_bytes()),
    source=digest(source.encode()),types=digest((work/'types.lsrk').read_bytes()),vectors=digest(raw.encode()),commands=commands)
evidence['rung2']=dict(tests=total,wasm=total,vectors=Counter(l.split('\t')[0] for l in raw.splitlines()),refused=['event wording'])
(group/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
