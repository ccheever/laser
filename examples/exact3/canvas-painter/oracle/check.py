import sys,os,json,re,platform,subprocess,hashlib,gzip
from pathlib import Path
s=Path(os.environ["S"]).resolve()
r=Path(os.environ.get("R",s/"unused"))
laser=os.environ["LASER"]
target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
e=dict(host=platform.platform(),rust=os.environ.get("EXACT3_PIN","fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f"),
       compiler=os.environ.get("K_PIN","dc92ac9bdf9c69cb80b57c2959c232341494323a"),runs=[])
def norm(text):
    for key,value in [(laser,"$LASER"),(s,"$S"),(target,"$CARGO_TARGET_DIR"),(r,"$RUST_TREE"),(Path.cwd(),"$CRATE")]:
        text=text.replace(str(key),value)
    return text
def run(*args,reject=False,cwd=None):
    cmd=list(map(str,args))
    p=subprocess.run(cmd,text=True,capture_output=True,cwd=cwd)
    name=norm(" ".join(cmd))
    e["runs"].append(dict(command=name,exit=p.returncode,cwd=norm(str(cwd or Path.cwd()))))
    if (p.returncode!=0)!=reject or (reject and 'FAIL' not in p.stdout+p.stderr):
        sys.exit(name+'\n'+p.stdout[-1500:]+p.stderr[-2500:])
    return p.stdout+p.stderr if cmd[0]==laser else p.stdout

def join(names):
    return '\n'.join(Path(f+'.lsrk').read_text() for f in names.split())
def build(name,src):
    path=s/(name+'.lsrk')
    path.write_text(src)
    v=run(laser,'verify',path,'--lean')
    a,n=map(int,re.search(r'(\d+)/(\d+) sites Lean-certified',v).groups())
    e.setdefault('rung1',{})[name]=dict(approved=a,residual=n-a)
    run(laser,'build',path,'--lean','--release','--emit-abi',s/'abi','--static-lib',s/('lib'+name+'.a'))
def test(name,src,reject=False):
    path=s/(name+'.lsrk')
    path.write_text(src)
    log=run(laser,'test',path,reject=reject)
    result=re.search(r'(\d+)/(\d+) passed',log)
    passed,total=map(int,result.groups())
    assert (passed<total if reject else passed==total) and total==src.count('pub fn test_cp_'), log[-500:]
    e['runs'][-1].update(passed=passed,total=total,expect_failure=reject)
    print(log[-250:],flush=True)
solid=join('vendor/gpu/painter/destination solid')
build('solid',solid)
files='vendor/base/002/text vendor/canvas/types vendor/canvas/codes vendor/canvas/list vendor/canvas/geom vendor/gpu/painter/types vendor/gpu/painter/lib vendor/gpu/painter/destination vendor/gpu/painter/path vendor/gpu/painter/stroke vendor/gpu/painter/raster vendor/gpu/painter/blur vendor/turn solid types store records image gradient shapes strokes dashes paint translate collect dash_double errors'
engine=join(files)
build('engine',engine)
if sys.argv[1:]==['build']:
    print(e["rung1"])
    sys.exit(0)
artifacts=run('cargo','build','--offline','--locked','--release','-p','exact-canvas-painter','-p','exact-canvas-painter-dash','--message-format=json',cwd=r)
libs={}
for row in map(json.loads,artifacts.splitlines()):
    for f in row.get('filenames',[]):
        if f.endswith('.rlib'): libs[row['target']['name']]=Path(f)
flags=['--edition=2024','-O','-Cpanic=abort','-L',s,'-lstatic=solid']
for name,f in libs.items(): flags+=['-L','dependency='+str(f.parent),'--extern',name+'='+str(f)]
if sys.argv[1:]==['bench']:
    body=(r/'canvas-painter/src/translate.rs').read_text()
    (s/'reference.rs').write_text(body[body.index("pub(crate) fn solid("):body.index("/// Clears ignore")])
    run("rustc","oracle/bench.rs",*flags,"-o",s/"bench")
    data=run(s/"bench")
    Path("oracle/bench.csv").write_text(data)
    print(data)
    sys.exit()
run('rustc','oracle/main.rs' ,*flags,'-o',s/'vectors')
data=run(s/'vectors')
Path('oracle/solid.txt').write_text(data)
tests=''
for i,line in enumerate(data.splitlines()):
    *vals,op,mode,x,y,z,a=line.split()
    args=','.join(k+': f32_from_bits('+v+')' for k,v in zip('rgba',vals)) + ',global: f32_from_bits('+vals[4]+')'
    tests+=f"""
pub fn test_cp_ink{i}() -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u32,4]=fixed_new()
	let kind=cp_solid({args},op: {op},edit dst: dst.as_mut_slice())
	return kind=={mode} and dst[0]=={x} and dst[1]=={y} and dst[2]=={z} and dst[3]=={a}
"""
test('solid_cases',solid+tests)
seeds=[('byte<255','byte<254'),('c*a+128','c*a+1'),('op!=16','op!=15'),('op<22','op<23')]
for i,(src,dst) in enumerate(seeds):
    assert solid.count(src)==1
    test('seed'+str(i),solid.replace(src,dst)+tests,True)
e['rung2']=dict(solid=len(data.splitlines()),mutations=len(seeds),arms=3)
import harvest, replay, integrate, limits
run("rustc","oracle/scenes.rs",*flags,"-o",s/"scenes")
os.environ['CP_TRACE']=str(s/'scenes.bin')
(s/'scenes.bin').unlink(missing_ok=True)
run(s/'scenes')
Path('oracle/scenes.bin').write_bytes((s/'scenes.bin').read_bytes())
del os.environ["CP_TRACE"]
vectors=hashlib.sha256(gzip.decompress(Path('oracle/callbacks.gz').read_bytes())).hexdigest()
tests=replay.cases()
test("replay",engine+Path("oracle/replay.lsrk").read_text()+"".join(tests))
e["rung2"]["sessions"]=len(tests)
e["rung2"]["callbacks"]=sum(t.count("if not cp_replay(") for t in tests)

private=re.split(r'(?=pub fn test_cp_)',Path('oracle/private.lsrk').read_text())[1:]
test('private',engine+'\n'.join(private))
e["rung2"]["private"]=len(private)
limit_digest=hashlib.sha256(gzip.decompress(Path('oracle/limits.gz').read_bytes())).hexdigest()
groups=limits.replay()
test('boundary',engine+Path('oracle/limits.lsrk').read_text()+''.join(groups))
e["rung2"]["boundary_groups"]=len(groups)
e["rung2"]["mutations"]+=replay.mutations(engine,tests+private+groups,test)
integrate.integration(s,r,run,e)
harvest.harvest(s,r,run,e)
assert vectors==e["trace"]["sha256"], "Rust vectors changed. Inspect the differences and re-run."
limits.probe(s,r,run,e)
assert limit_digest==e["boundaries"]["sha256"], "Rust boundary vectors changed"
link=s/'link'
link.mkdir(exist_ok=True)
host=re.search(r"host: (.*)",run("rustc","-vV")).group(1)
tool=Path(run('rustc','--print','sysroot').strip())/'lib/rustlib'/host/'bin/rust-lld'
ld=link/'wasm-ld-21'
ld.unlink(missing_ok=True)
ld.symlink_to(tool)
os.environ['PATH']=str(link)+':'+os.environ['PATH']
for name in ['solid','engine']:
    cmd=[laser,'build',str(s/(name+'.lsrk')),'--lean','--release','--target=wasm32','-o',str(s/(name+'.wasm'))]
    p=subprocess.run(cmd,capture_output=True,text=True)
    result=dict(command=norm(' '.join(cmd)),exit=p.returncode)
    e['wasm_'+name]=result
    if p.returncode:
        result['output']=p.stderr[:600]
        print('wasm32',name,'failed',p.stderr[:150])
        assert name=='engine' and 'LaserArena' in p.stderr,p.stderr
    if name=='solid':
        run('node','oracle/wasm.js')
        result['vectors']=len(data.splitlines())
Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')
