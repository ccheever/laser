import os,json,sys,subprocess,shutil,re
from pathlib import Path as P
from bridge import adapt
name=P.cwd().name
game=P(os.environ['RUST_TREE'])/'game'
path,dep={'sounding':('web/sounding','native/sound'),'guide':('guide','save-check'),'sky':('sky','fixtures/storm')}[name]
crate='exact_game_'+path.replace('/','_')
out=P(os.environ['CARGO_TARGET_DIR'])/('port-'+name)
stage=out/'stage'
source=game/path
root=stage/path
dst=root/'src'
dst.mkdir(exist_ok=True,parents=True)
def replace(text, signature, body):
    i=text.index('{',text.index(signature))
    n=1
    for j in range(i+1,len(text)):
        n+=(text[j]=='{')-(text[j]=='}')
        if n==0:return text[:i+1]+'\n'+body+'\n'+text[j:]
    raise RuntimeError(signature)
adapt(source,dst,replace)
libs={}
dirs=set()
for row in P(sys.argv[1]).read_text().splitlines():
    if not row.startswith('{'):continue
    a=json.loads(row)
    for f in a.get('filenames',[]):
        if f.endswith(('.rlib','.so','.dylib')):
            dirs.add(P(f).parent)
            if f.endswith('.rlib') or 'proc-macro' in a['target']['kind']: libs[a['target']['name']]=f
def call(*args,cwd=source):
    print(' '.join(str(x) for x in args[:5]),flush=True)
    return subprocess.run(list(map(str,args)),check=True,cwd=cwd,stdout=subprocess.PIPE,text=True).stdout
def rust(*args,pkgs=(),cwd=source):
    os.environ['CARGO_PKG_NAME']=re.search(r'^name = "([^"]+)"',(cwd/'Cargo.toml').read_text(),re.M).group(1)
    options=[]
    for d in sorted(dirs):options+=['-L','dependency='+str(d)]
    for depname in sorted(pkgs):
        if depname in libs: options+=['--extern',depname+'='+libs[depname]]
    call('rustc','--edition=2021',*args,*options,cwd=cwd)
def packages(folder):
    return set(x.replace('-','_') for x in re.findall(r'^([a-z][a-z0-9-]*)(?:\.workspace)?\s*=',(folder/'Cargo.toml').read_text(),re.M))
klib=out/'libk.rlib'
rust('--crate-name','k','--crate-type=rlib',out/'abi'/(name+'.rs'),'-L','native='+str(out),'-l','static='+name,'-o',klib)
lib=out/('lib'+crate+'.rlib')
libs['k']=str(klib)
dirs.add(out)
# Only the original compile-time Effect declaration uses generated data.
decl=out/'effect_constants'
rust(P.cwd()/'oracle/adapter/constants.rs','-o',decl,pkgs={'k'})
p=dst/'vortex.rs'
s=p.read_text()
p.write_text(s[:s.index('const VORTEX_STEPS')]+call(decl)+s[s.index('    fn parameters('):])
os.environ['CARGO_MANIFEST_DIR']=str(source)
rust('--crate-name',crate,'--crate-type=rlib',dst/'lib.rs','-o',lib,pkgs=packages(source)|{'k'})
libs[crate]=str(lib)
entry=dst/'lib.rs'
# Observe a working call first. Compile a second copy whose chosen K call
# is bypassed, insist that it links, then require the same assertion to fail.
def exercise(tag, library):
    libs[crate]=str(library)
    exe=out/('smoke_'+tag)
    rust(P.cwd()/'oracle/adapter/smoke.rs','-o',exe,pkgs={crate,'exact_game_core'})
    result=subprocess.run([exe],capture_output=True,text=True)
    if tag=='original':
        assert result.returncode==0,result.stderr
    else:
        assert result.returncode!=0 and 'panicked' in result.stderr,result.stderr
exercise('original',lib)
target,before,after={
 'sky':('vortex.rs','k::sky_vortex_validate(&self.row()).unwrap()','0u32'),
 'sounding':('lib.rs','k::sounding_bank(&mut bytes).unwrap()','0u32'),
 'guide':('bridge.rs','k::guide_check(guide.as_bytes(),source.as_bytes()).unwrap()','0u32')
}[name]
file=dst/target
saved=file.read_text()
assert saved.count(before)==1
try:
    file.write_text(saved.replace(before,after))
    bad=out/'libskipped.rlib'
    rust('--crate-name',crate,'--crate-type=rlib',entry,'-o',bad,pkgs=packages(source)|{'k'})
    exercise('skipped',bad)
finally:
    file.write_text(saved)
    libs[crate]=str(lib)
print('Rejected adapter bypass of '+before,flush=True)
results={}
def test(folder,f,unit=False):
    os.environ['CARGO_MANIFEST_DIR']=str(folder)
    exe=out/('check_'+f.stem)
    pkgs=packages(folder)|{crate,'k',re.search(r'^name = "([^"]+)"',(folder/'Cargo.toml').read_text(),re.M).group(1).replace('-','_')}
    if unit:pkgs.remove(crate)
    rust('--test',f,'--crate-name',crate if unit else f.stem,'-o',exe,pkgs=pkgs,cwd=folder)
    try:
        log=call(exe,'--test-threads=1',cwd=folder)
    except subprocess.CalledProcessError as error:
        print(error.stdout,flush=True)
        raise
    print(log,flush=True)
    results[str(folder.relative_to(game))+'/'+f.name]=int(re.search(r'(\d+) passed;',log).group(1))
if len(sys.argv)==3 and sys.argv[2]=='witness':sys.exit()
if len(sys.argv)==2:
    from controls import audit
    def compile_control(path):
        rust('--crate-name',crate,'--crate-type=rlib','--emit=metadata','-Awarnings',path,
             '-o',out/'control.rmeta',pkgs=packages(source)|{'k'})
    counts=audit(name,source,dst,compile_control)
    (out/'controls.json').write_text(json.dumps(counts))
if name!='sounding' and 'dependent' not in sys.argv:test(source,dst/'lib.rs',True)
for f in sorted((source/'tests').glob('*.rs')):
    if 'dependent' not in sys.argv:test(source,f)
if len(sys.argv)<3 or sys.argv[2]=='dependent':
    consumer=game/dep
    if name=='sky':
        rust('--crate-name','exact_game_storm','--crate-type=rlib',consumer/'src/lib.rs','-o',out/'libexact_game_storm.rlib',pkgs=packages(consumer),cwd=consumer)
        libs['exact_game_storm']=str(out/'libexact_game_storm.rlib')
        test(consumer,consumer/'examples/review.rs')
    for f in sorted((consumer/'tests').glob('*.rs')):
        test(consumer,f)
(out/'integrated.json').write_text(json.dumps(results,indent=2))
