import workspace,vectors
import csv, hashlib, json, os, platform, re, shutil, subprocess, sys
from pathlib import Path as P

laser=os.environ['LASER']
work=P(os.environ['TMPDIR']).resolve()
rust=P(os.environ['RUST_TREE']).resolve() if os.environ.get('RUST_TREE') else None
pkg=rust/'engine/core-engine' if rust else None
abi=work/'abi'
src=work/'viewport.lsrk'
report=dict(host=platform.platform(),exact3=os.environ['EXACT3_PIN'],compiler=os.environ['K_PIN'],
            laser_sha256=hashlib.sha256(P(laser).read_bytes()).hexdigest(),rungs={},passed=False)
stage={}
def test_env():
    # Keep Laser's two native arms and all sanitizer flags. Clang removes
    # only the forced linker choice, so it uses the host's default linker.
    env=dict(os.environ,CCC_OVERRIDE_OPTIONS='#x-fuse-ld=lld')
    if sys.platform=='darwin':
        # Select a matching compiler, runtime and SDK, even with Homebrew first.
        def xcrun(*args):
            return subprocess.check_output(['xcrun','--sdk','macosx',*args],text=True).strip()
        env['SDKROOT']=xcrun('--show-sdk-path')
        env['PATH']=str(P(xcrun('--find','clang')).parent)+os.pathsep+env['PATH']
    return env

def test_linker():
    env=test_env()
    # Bound startup of the sanitizer runtime itself. A bad runtime must
    # fail the gate, never turn a skipped arm into a passing test.
    binary=work/'sanitizer_probe'
    cmd=['clang','-x','c','-','-fuse-ld=lld','-fsanitize=address,undefined',
         '-fno-sanitize-recover=all','-o',str(binary)]
    subprocess.run(cmd,input='int main(void) { return 0; }\n',env=env,text=True,check=True)
    subprocess.run([binary],env=env,timeout=30,check=True)
    stage['native_link']=dict(compiler=subprocess.check_output(['clang','--version'],env=env,text=True).splitlines()[0],
        CCC_OVERRIDE_OPTIONS=env['CCC_OVERRIDE_OPTIONS'],sanitizer_probe='passed',command=' '.join(cmd[:-1]+[binary.name]))

def run(*cmd,cwd=None,negative=False):
    name=' '.join(map(str,cmd)).replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(str(work)+'/','').replace(str(work.parent),'$CARGO_TARGET_DIR').replace(laser,'laser').replace(str(rust),'$RUST_TREE')
    stage.setdefault('commands',[]).append(name)
    print(name,flush=True)
    env=test_env() if cmd[:2]==(laser,'test') else None
    p=subprocess.run(cmd,cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if negative:
        if p.returncode and 'FAIL test_ce_' in p.stdout: return p.stdout
    elif p.returncode==0: return p.stdout
    raise RuntimeError(f'{name} returned {p.returncode}\n{p.stdout[-3000:]}')

def production():
    parts=[P(p).read_text() for p in P("join.list").read_text().splitlines()]
    import link
    return "\n".join([*parts,link.deps()])+"\n"

def build():
    global stage
    stage=report['rungs'][1]={}
    latest=max(p for p in P('../../../base/snapshot').iterdir() if p.name.isdigit())
    for file in sorted(P('vendor/base').rglob('*.lsrk')):
        assert file.read_bytes()==(latest/file.relative_to('vendor/base/006')).read_bytes(),file
        print(file,'matches',latest,flush=True)
        stage.setdefault('base',{})[str(file)]=latest.name
    import link
    assert P('support/schema.lsrk').read_text()==link.schema()
    abi.mkdir(exist_ok=True)
    src.write_text(production())
    names=re.findall(r'(?m)^(?:pub )?(?:fn|const|record|sum|owner) +([A-Za-z_][A-Za-z_0-9]*)',src.read_text())
    assert len(set(names))==len(names), 'duplicate symbol in production'
    stage['unique_declarations']=len(names)
    run(laser,'check',src)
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
    cargo=run('cargo','build','--offline','--locked','--release','-p','exact-core','-p','exact-engine-api','-p','exact-schema','--message-format=json',cwd=rust)
    cargo+=run('cargo','build','--offline','--locked','--release','-p','libm','--message-format=json',cwd=rust)
    libs={}
    for line in cargo.splitlines():
        if line.startswith('{'):
            event=json.loads(line)
            for path in event.get('filenames',[]):
                if path.endswith(('.rlib','.so','.dylib')): libs[event['target']['name']]=P(path)
    body=(pkg/'src/viewport.rs').read_text()
    def item(name):
        start=body.index("pub(super) fn "+name+"(")
        return body[start:body.index('\n}',start)+2]
    (work/'sample_body.rs').write_text('\n'.join(item(n) for n in ('sample','after','paragraph_hyphens','field_white_space')))
    shutil.copy('oracle/observations.rs',work)
    for name in ['effects','retire']:
        shutil.copy(P('oracle/adapter',name+'.rs'),work)
    shutil.copy('oracle/sample.rs',work)
    shutil.copy('oracle/strings.rs',work)
    enum=body[body.index('pub enum KeyboardPolicy'):body.index('fn to_core_segment')]
    policy=body[body.index('            "resizes-content"'):].split('\n        }',1)[0]
    dismissal=body[body.index('                "on-drag"'):].split('\n            }',1)[0]
    (work/'matches.rs').write_text(enum+'fn original_policy(s:&str)->Option<KeyboardPolicy>{match s{'+policy+'}}\n'+
                                    'fn original_dismissal(s:&str)->u32{match s{'+dismissal+'}}\n')
    args=[]
    for parent in sorted(set(p.parent for p in libs.values())):
        args+=['-L','dependency='+str(parent)]
    for name in ['exact_core','exact_engine_api','exact_schema','libm']:
        args+=['--extern',name+'='+str(libs[name])]
    run('rustc','--edition=2021','-O','-Cpanic=abort','sample.rs','-L','abi','-lstatic=viewport',*args,cwd=work)
    if bench:
        code='import subprocess,resource,sys; subprocess.run(["./sample","bench"],check=True);print("combined peak RSS",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss,"bytes" if sys.platform=="darwin" else "KiB")'
        output=run(sys.executable,'-c',code,cwd=work)
        print('calls rust_ns k_ns checksum')
        print(output,end='')
        return
    n,diff=map(int,run(work/'sample','insets').split())
    assert n>=1000000
    stage['insets']=dict(libm='0.2.16',matched=n,platform_differences=diff)
    n,bad=map(int,run(work/'sample','strings').split())
    assert n>=1000000 and bad>0
    stage['strings']=dict(per_entry=n,invalid_utf8=bad,entries=['keyboard_policy','dismissal','shown','layout_refusal'])
    stage['gap_comparisons']=int(run(work/'sample','gaps'))
    assert stage['gap_comparisons']>=1000000
    compare('observations',run(work/'sample','observations'))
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
    test_linker()
    tests=sample_tests()+vectors.traces()+vectors.observations()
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
    mutant=work/'mutant.lsrk'
    literal='fn ce_viewport_literal(a,b:Slice[u8]) -> bool:\n\tif a.len!=b.len: return false\n\tfor i in 0..<a.len:'
    for a,b in [(literal,literal.replace('0..<','1..<')),('dst[0]=w\n\tdst[1]=h\n\tdst[2]=core_font_points','dst[0]=w\n\tdst[1]=w\n\tdst[2]=core_font_points'),('return CE_VIEWPORT_FONT_RANGE','return CE_VIEWPORT_INVALID'),('merged[i]=old[i]','merged[i]=0'),('draft[9]=size[2]','draft[9]=old[9]'),('if changed and before!=after','if changed and before==after'),('if error!=0:', 'if error==0:'),
                ('ce_viewport_gap(clearance)/units','f64_to_f32(i64_to_f64(clearance))/units'),
                ('if op==3 and ce_viewport_poll(value==1)==2:', 'if op==3 and ce_viewport_poll(value==0)==2:'),
                ('if f[4]>=f[7]: return CE_VIEWPORT_STALE','if false: return CE_VIEWPORT_STALE'),
                ('if reply.count>req.capacity','if reply.count>=req.capacity'),
                ('if not recorded: return ce_viewport_issue','if recorded: return ce_viewport_issue'),
                ('if minimum: return 2','if minimum: return 1'),
                ('if first_done: return 2','if first_done: return 0'),
                ('if verdict==0: return height','if verdict==0: return previous'),
                ('if s[9]>1: return 16','if s[9]>0: return 16')]:
        assert code.count(a)==1,a
        mutant.write_text(code.replace(a,b))
        run(laser,'test',mutant,negative=True)
        stage['refused'].append(a+' -> '+b)
    probe.write_text(code)

def main():
    global stage
    if 'k' in sys.argv:
        build()
        stage=report['rungs'][2]={}
        test()
        print('K replay',stage['tests'],'Wasm',stage['wasm'],'refused',len(stage['refused']))
        return
    report['rustc']=run('rustc','--version').strip()
    assert report['rustc'].startswith('rustc 1.100.1 ')
    for row in csv.DictReader(open('coverage.csv')):
        assert (rust/row['rust_path']).read_bytes().count(b'\n')==int(row['rust_lines'])
    build()
    if 'bench' in sys.argv: return samples(True)
    stage=report['rungs'][2]={}
    test()
    compare('sample',samples())
    trace,cases=workspace.harvest(rust,work,run)
    compare("capture",trace)
    stage["rust_cases"]=cases
    report['verified_rung']=2
    import integrate
    stage=report['rungs'][3]={}
    integrate.integration(rust,work,abi,stage)
    report['passed']=stage['passed']
    if not stage['passed']:
        assert stage['engine']['blocker']==stage['stock_contract']['blocker']
        print('Rung 2 passed. Rung 3 blocked by stock E0063.',flush=True)

if __name__=='__main__':
    try: main()
    except Exception as exc:
        report['error']=str(exc)
        raise
    finally:
        if 'bench' not in sys.argv and 'k' not in sys.argv: P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
