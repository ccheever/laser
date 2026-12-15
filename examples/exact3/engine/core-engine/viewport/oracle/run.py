import workspace,vectors
import csv, hashlib, json, os, platform, re, resource, shutil, subprocess, sys
from pathlib import Path as P

laser=os.environ['LASER']
work=P(os.environ['TMPDIR']).resolve()
rust=P(os.environ['RUST_TREE']).resolve()
pkg=rust/'engine/core-engine'
abi=work/'abi'
src=work/'viewport.lsrk'
report=dict(host=platform.platform(),exact3=os.environ['EXACT3_PIN'],compiler=os.environ['K_PIN'],
            laser_sha256=hashlib.sha256(P(laser).read_bytes()).hexdigest(),rungs={},passed=False)
stage={}
def run(*cmd,cwd=None,negative=False):
    name=' '.join(map(str,cmd)).replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(str(work)+'/','').replace(str(work.parent),'$CARGO_TARGET_DIR').replace(laser,'laser').replace(str(rust),'$RUST_TREE')
    stage.setdefault('commands',[]).append(name)
    print(name,flush=True)
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if negative:
        if p.returncode and 'FAIL test_ce_' in p.stdout: return p.stdout
    elif p.returncode==0: return p.stdout
    raise RuntimeError(f'{name} returned {p.returncode}\n{p.stdout[-3000:]}')

def production():
    parts=[P(p).read_text() for p in P("join.list").read_text().splitlines()]
    owner=P(os.environ.get("CE_HOME",".."))
    state=(owner/"state/state.lsrk").read_text()
    points=state[state.index("@export_abi\n"+"pub fn ce_state_points"):state.index("// A boxed environment")]
    clock=next(s for s in (owner/"state/clock_arm.lsrk").read_text().splitlines() if s.startswith("const CE_STATE_MAX_CLOCK:"))
    return "\n".join([*parts,points,clock])+"\n"

def build():
    global stage
    stage=report['rungs'][1]={}
    abi.mkdir(exist_ok=True)
    src.write_text(production())
    report['source_sha256']=hashlib.sha256(src.read_bytes()).hexdigest()
    for arch in ['native64','wasm32']:
        flags=['--lean','--target='+arch]
        data=json.loads(run(laser,'verify',src,*flags,'--json'))
        assert data['ok'] and data['lean_certify_ok'] and data['verification_mode']=='lean4'
        n=data['lean_approved_sites']
        stage[arch]=dict(approved=n,residual=data['lean_total_sites']-n)
        args=['-o',work/'viewport.wasm'] if arch=='wasm32' else ['--emit-abi',abi,'--static-lib',abi/'libviewport.a']
        run(laser,'build',src,*flags,'--release',*args)

def samples(bench=False):
    cargo=run('cargo','build','--offline','--locked','--release','-p','exact-core','-p','exact-engine-api','--message-format=json',cwd=rust)
    libs={}
    for line in cargo.splitlines():
        if line.startswith('{'):
            event=json.loads(line)
            for path in event.get('filenames',[]):
                if path.endswith(('.rlib','.so','.dylib')): libs[event['target']['name']]=P(path)
    body=(pkg/'src/viewport.rs').read_text()
    start=body.index('pub(super) fn sample(')
    (work/'sample_body.rs').write_text(body[start:body.index('\n}',start)+2])
    shutil.copy('oracle/sample.rs',work)
    args=[]
    for parent in sorted(set(p.parent for p in libs.values())):
        args+=['-L','dependency='+str(parent)]
    for name in ['exact_core','exact_engine_api']:
        args+=['--extern',name+'='+str(libs[name])]
    run('rustc','--edition=2021','-O','-Cpanic=abort','sample.rs','-L','abi','-lstatic=viewport',*args,cwd=work)
    if bench:
        code='import subprocess,resource; subprocess.run(["./sample","bench"],check=True);print("combined peak RSS",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)'
        print('calls rust_ns k_ns checksum')
        print(run(sys.executable,'-c',code,cwd=work))
        return
    return run(work/'sample')

def compare(name,data):
    path=P('oracle',name+'.tsv')
    if 'record' in sys.argv: path.write_text(data)
    assert data and path.read_text()==data, name+' differs'
    stage[name+'_vectors']=len(data.splitlines())

def sample_tests():
    cases=[]
    for line in P('oracle/sample.tsv').read_text().splitlines():
        v,r=map(json.loads,line.split('\t'))
        cases.append(f'\tif not ce_viewport_test_sample(w:{v[0]},h:{v[1]},f:{v[2]},status:{r[0]},x:{r[1]},y:{r[2]},body:{r[3]}): return false')
    tests="""fn ce_viewport_test_sample(w,h,f,status,x,y,body:u32) -> bool:
	var a: FixedArray[u32,3]=fixed_new()
	for i in 0..<3: a[i]=99
	let code=ce_sample(width:w,height:h,font:f,edit dst:a.as_mut_slice())
	return code==status and a[0]==x and a[1]==y and a[2]==body

@export_abi
pub fn test_ce_viewport_short() -> bool:
	var a: FixedArray[u32,2]=fixed_new()
	a[0]=7
	return ce_sample(width:0,height:0,font:0,edit dst:a.as_mut_slice())==3 and a[0]==7
"""
    for i in range(0,len(cases),20):
        tests+=f'\n@export_abi\npub fn test_ce_viewport_sample_{i}() -> bool:\n'+'\n'.join(cases[i:i+20])+'\n\treturn true\n'
    return tests

def test():
    tests=sample_tests()+vectors.traces()
    probe=work/'test.lsrk'
    code=production()+tests
    probe.write_text(code)
    out=run(laser,'test',probe)
    print(out[-600:])
    n,total=map(int,re.search(r'(\d+)/(\d+) passed',out).groups())
    assert n==total and n
    stage.update(tests=n,arms=['native -O3','forced checks ASan/UBSan','Pilot'])
    wasm=work/'test.wasm'
    run(laser,'build',probe,'--lean','--target=wasm32','--release','-o',wasm)
    stage['wasm']=int(run('node','../oracle/wasm_test.js',wasm))
    assert n==stage['wasm']
    stage['refused']=[]
    for a,b in [('dst[0]=w\n\tdst[1]=h\n\tdst[2]=core_font_points','dst[0]=w\n\tdst[1]=w\n\tdst[2]=core_font_points'),('return CE_VIEWPORT_FONT_RANGE','return CE_VIEWPORT_INVALID'),('merged[i]=old[i]','merged[i]=0'),('draft[9]=size[2]','draft[9]=old[9]'),('if changed and before!=after','if changed and before==after'),('if error!=0:', 'if error==0:')]:
        assert code.count(a)==1
        probe.write_text(code.replace(a,b))
        run(laser,'test',probe,negative=True)
        stage['refused'].append(a+' -> '+b)
    probe.write_text(code)

def main():
    global stage
    report['rustc']=run('rustc','--version').strip()
    assert report['rustc'].startswith('rustc 1.100.1 ')
    for row in csv.DictReader(open('coverage.csv')):
        assert (rust/row['rust_path']).read_bytes().count(b'\n')==int(row['rust_lines'])
    build()
    if 'bench' in sys.argv: return samples(True)
    stage=report['rungs'][2]={}
    compare('sample',samples())
    trace,cases=workspace.harvest(rust,work,run)
    compare("capture",trace)
    stage["rust_cases"]=cases
    test()
    report['passed']=True

if __name__=='__main__':
    try: main()
    except Exception as exc:
        report['error']=str(exc)
        raise
    finally:
        if 'bench' not in sys.argv: P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
