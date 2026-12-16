import csv, hashlib, json, os, platform, re, shutil, struct, subprocess, sys, tempfile
from pathlib import Path

here = Path.cwd()
oracle = here/'oracle'
env = os.environ
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
target = Path(env['CARGO_TARGET_DIR']).resolve()
work = target/'fp'
work.mkdir(exist_ok=True, parents=True)
rust = Path(env.get('RUST_TREE','.')).resolve()
if mode == 'replay':
    temp = tempfile.TemporaryDirectory(dir=work)
    work = Path(temp.name)
env['TMPDIR'] = str(work)
modules = ['words','index','levels','answers','queries','params','uses','reads','sites','components','policy','spans','plan_reads','instances','diagnostic','projection','visitors','steps','library']
info = dict(host=platform.platform(), rungs={'1':[], '2':[], '3':[]})

def run(cmd, cwd=work, rung=2, data=None):
    cmd=list(map(str,cmd))
    line=' '.join(cmd).replace(laser,'$LASER').replace(str(here),'$HERE').replace(str(work),'$WORK').replace(str(target),'$TARGET')
    print(line,flush=True)
    p=subprocess.run(cmd,cwd=cwd,input=data,text=True,stdout=subprocess.PIPE)
    row=dict(command=line,exit=p.returncode)
    info['rungs'][str(rung)].append(row)
    if p.returncode:
        if '--json' in cmd: print(p.stdout[:1100])
        else: print(p.stdout[-1200:])
        p.check_returncode()
    m=re.search(r'LEAN (\d+)/(\d+)',p.stdout)
    if m:
        a,n=map(int,m.groups())
        row.update(approved=a,total=n,residual=n-a)
    return p.stdout

def harvest():
    report=run(['cargo','test','--offline','--locked','-p','contract','--test','it','--no-run','--message-format=json'],rust)
    artifacts=[json.loads(line) for line in report.splitlines() if line.startswith('{')]
    libs={Path(f).stem.split('-')[0][3:]:Path(f) for a in artifacts for f in a.get('filenames',[]) if f.endswith('.rlib')}
    args=['--edition=2024',str(oracle/'harvest.rs'),'-o','harvest']
    for d in sorted({f.parent for a in artifacts for f in map(Path,a.get('filenames',[]))}): args+=['-L','dependency='+str(d)]
    for name in ['contract']: args+=['--extern',name+'='+str(libs[name])]
    (work/'harvest.args').write_text('\n'.join(args)+'\n')
    run(['rustc','@harvest.args'])
    pairs=[]
    for row in csv.DictReader(open('coverage.csv')):
        text=(rust/row['rust_path']).read_text()
        assert len(text.splitlines())==int(row['rust_lines'])
        if row['kind']=='test':
            # Sample quoted spellings within each case. These are lexical
            # observations only. Integration separately runs the entire case.
            for case in text.split('#[test]')[1:]:
                tokens=re.findall(r'"([-a-zA-Z0-9._]+)"',case)
                pairs.extend((s,s) for s in dict.fromkeys(tokens))
    uses=(rust/'contract/cli/src/forma_uses.rs').read_text().split('fn a_name_is_matched_whole()')[1]
    pairs+=re.findall(r'names\(\s*"([^"]+)",\s*"([^"]+)"',uses)
    pairs+= [('a. a!','a'),('é',''),('a!', ''), ('aa','aaa'),('aa a','a'),('','')]
    raw=run(['./harvest'],data=''.join(a+'\t'+b+'\n' for a,b in sorted(set(pairs))))
    vectors=oracle/'vectors.tsv'
    if mode=='capture': vectors.write_text(raw)
    assert raw==vectors.read_text(),'Oracle output changed'
    info['vectors']=len(raw.splitlines())
    from levels import collect
    (work/'snapshot_libs.json').write_text(json.dumps({k:str(libs[k]) for k in ['sha2', 'exact_plan_kernel_helpers', 'libc', 'contract_syntax']}))
    info["designs"]=collect(rust,work,oracle,libs,args,run,mode)

def literal(b):
    return 'b"'+''.join('\\x%02x'%c for c in b)+'"'

def cases():
    raw=[]
    for line in (oracle/'vectors.tsv').read_text().splitlines():
        tag,a,b,x,y=line.split('\t')
        a,b=bytes.fromhex(a),bytes.fromhex(b)
        raw.append(struct.pack('<IIBB',len(a),len(b),int(x),int(y))+a+b)
    out=(oracle/'words.lsrk').read_text()
    for i in range(0,len(raw),100):
        out+=f'\n@export_abi\npub fn test_cli_fp_words_{i}() -> bool:\n\treturn cli_fp_words_case({literal(b"".join(raw[i:i+100]))})\n'
    from levels import tests
    return out+tests(oracle,literal)

def stage():
    import providers,graph
    info["graph_policy"]=dict(sha256=hashlib.sha256(graph.source.read_bytes()).hexdigest(),vectors=len(graph.vectors.read_text().splitlines()))
    shutil.copy("flow_rows.lsrk",work)
    shutil.copy("node_ids.lsrk",work)
    shutil.copy("name_rows.lsrk",work)
    providers.stage(work)
    for f in (here/'vendor/base').glob('*.lsrk'):
        if mode!='replay':
            latest=max((here/'../../../base/snapshot').glob('[0-9]*'))
            assert f.read_bytes()==(latest/f.name).read_bytes()
            info['snapshot']=latest.name
        shutil.copy(f,work)
    if mode!='replay': print('base snapshot', info['snapshot'],flush=True)
    wire=Path("vendor/core-eval/wire.lsrk")
    assert wire.read_bytes()==Path("../../../engine/core-eval/wire.lsrk").read_bytes()
    src=wire.read_text().splitlines()[0]+'\n'+'\n'.join(Path(m+'.lsrk').read_text() for m in modules)
    src+="\n"+graph.source.read_text()
    shutil.copy(Path(env.get('FP_SHARED',here.parent/'shared.lsrk')),work)
    src='\n'.join([s for s in src.splitlines() if s.startswith('from ')]+[s for s in src.splitlines() if not s.startswith('from ')])
    (work/'forma.lsrk').write_text(src)
    if mode=='replay': return
    run([laser,'build','forma.lsrk','--lean','--release','--static-lib','libforma.a','--emit-abi','abi'],rung=1)
    assert 'approved' in info['rungs']['1'][-1]

def replay():
    import graph,extra,bytecode,sites,components,policy,spans,plan,nodes,diagnostic,projection,visitors,steps,library
    s=(work/'forma.lsrk').read_text()+'\n'+cases()+'\n'+extra.tests(oracle,literal)+"\n"+bytecode.tests(oracle,literal)+sites.tests(oracle,literal)+components.tests(oracle,literal)+policy.tests(oracle,literal)+spans.tests(oracle,literal)+plan.tests(oracle,literal)+nodes.tests(oracle,literal)+diagnostic.tests(oracle,literal)+projection.tests(oracle,literal)+visitors.tests(oracle,literal)+steps.tests(oracle,literal)+library.tests(oracle,literal)+graph.tests()
    (work/'cases.lsrk').write_text(s)
    expected=re.findall(r'^pub fn (test_\w+)\(',s,re.M)
    p=json.loads(run([laser,'test','cases.lsrk','--pilot-fuel','200000000','--json']))
    row=info['rungs']['2'][-1]
    row.update({k:p[k] for k in ('ok','passed','failed','arms','fuel_exhausted')})
    entry,=p['entries']
    assert p['ok'] and p['passed']==len(expected)>0 and not p['fuel_exhausted']
    assert entry['status']=='complete' and entry['path']=='cases.lsrk'
    assert sorted(t['name'] for t in entry['tests'] if t['status']=='passed')==sorted(expected)
    if mode=='replay': return
    exports=[arg for n in expected for arg in ['--wasm-export','laser_'+n]]
    run([laser,'build','cases.lsrk','--target=wasm32','--lean','--release',*exports,'-o','cases.wasm'],rung=1)
    n=int(run(['node',oracle/'wasm.js']))
    assert n==len(expected)
    info['rungs']['2'][-1]['passed']=n

def main():
    stage()
    if mode=='replay': return replay()
    if mode=='build': return
    if mode=='bench':
        from bench import bench
        samples=bench(oracle,work,rust,run)
        Path('oracle/bench.json').write_text(json.dumps(samples,indent=2)+'\n')
        return
    version=run([laser,'--version'],rung=1).strip()
    info.update(compiler_pin=re.search(r'git=([a-f0-9]+)',version)[1],compiler=version,
                exact3_pin=env.get('EXACT3_PIN') or run(['git','rev-parse','HEAD'],rust).strip(),
                rustc_version=run(['rustc','--version']).strip())
    harvest()
    replay()
    info['observations']={f.stem:len(f.read_text().splitlines()) for f in sorted(oracle.glob('*.tsv'))}
    info['implementation']={m:hashlib.sha256(Path(m+'.lsrk').read_bytes()).hexdigest() for m in modules+['flow_rows','node_ids','name_rows']}
    if mode in ('check','verify'):
        import controls,generate,sweep
        import snapshots
        info['supplemental']=snapshots.compare(oracle,work,rust)
        info['controls']=controls.runtime(oracle,work,rust,run)
        info['generated']=generate.compare(oracle,work,run,1000000)
        info['sweeps']=sweep.verify()
        print('Verified',len(info['sweeps']),'mutation records',flush=True)
    Path('evidence.json').write_text(json.dumps(info,indent=2)+'\n')

if __name__=="__main__": main()
