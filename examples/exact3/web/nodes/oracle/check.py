import hashlib
import json
import os
import platform
import re
import subprocess
import sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
report = dict(host=platform.platform(), compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'])
stage = report['rung1'] = dict(commands=[])

def run(*args, reject=False, **kw):
    cmd = list(map(str,args))
    stage['commands'].append(' '.join(cmd).replace(laser,'$LASER').replace(str(work),'$TMPDIR').replace(env['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR'))
    print(stage['commands'][-1], flush=True)
    result = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, **kw)
    if bool(result.returncode) != reject:
        raise RuntimeError(result.stdout[-3500:])
    return result.stdout

def literal(data):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else '\\x%02x'%b for b in data)+'"'

def prepare():
    src = work/'webnodes.lsrk'
    from stage import stage_modules, sources
    stage_modules(work)
    src.write_text(sources())
    report['source_sha256'] = hashlib.sha256(src.read_bytes()).hexdigest()
    for target, flags in [('native',['--emit-abi',work,'--static-lib',work/'libnodes.a']),
                          ('wasm32',['--target=wasm32','-o',work/'nodes.wasm'])]:
        result=run(laser,'build',src,'--release','--lean',*flags)
        a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',result).groups())
        stage[target]=dict(approved=a,residual=t-a)
    return src.read_text()

def links():
    rust=Path(env['RUST_TREE'])
    report['rustc']=run('rustc','--version').strip()
    assert report['rustc'].split()[1] in (rust/'rust-toolchain.toml').read_text()
    props=(rust/'web/src/props.rs').read_text()
    harness=work/'links.rs'
    harness.write_text(props[props.index('pub(crate) fn exact_link_window'):props.index('pub(crate) fn has_prop')]+Path('oracle/links.rs').read_text())
    exe=work/'links'
    run('rustc','--edition=2021','-O',harness,'-L',work,'-lstatic=nodes','-o',exe,
        env=dict(env,WINDOW_TEST=str(rust/'web/tests/multi_window_1212.rs')))
    if mode=='bench':
        pairs=[]
        for i in range(5):
            sample={}
            for arm in (['rust','k'] if i%2==0 else ['k','rust']):
                code='import resource,subprocess,sys;subprocess.run(sys.argv[1:],check=True);print(resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)'
                ns,checksum,count,rss=map(int,run(sys.executable,'-c',code,exe,arm).split())
                sample[arm]=dict(ns=ns,checksum=checksum,calls=count,ru_maxrss=rss)
            assert sample['rust']['checksum']==sample['k']['checksum']
            pairs.append(sample)
            print(sample,flush=True)
        Path('baseline.json').write_text(json.dumps(dict(workload='merge_noopener',host=report['host'],compiler_pin=env['K_PIN'],rust_pin=env['EXACT3_PIN'],rustc=report['rustc'],pairs=pairs),indent=2)+'\n')
        return
    data=run(exe,'vectors')
    vectors=Path('oracle/links.tsv')
    if mode=='capture': vectors.write_text(data)
    assert data==vectors.read_text()
    stage['links']=len(data.splitlines())
    stage['wasm']=int(run('node','oracle/wasm.mjs',work/'nodes.wasm'))
    assert stage['wasm']==stage['links']
    stage['wasm_tables']=int(run('node','oracle/tables.mjs',work/'nodes.wasm'))
    assert stage['wasm_tables']==1059
    tests=[]
    for kind in ['window','noopener']:
        lines=[f'pub fn test_web_nodes_{kind}() -> u32:', '\tvar dst: FixedArray[u8,256]=fixed_new()']
        for i,line in enumerate(data.splitlines(),1):
            op,raw,ans=line.split('\t')
            if op!=kind: continue
            value=literal(bytes.fromhex(raw))
            expected=bytes.fromhex(ans)
            call=f'web_nodes_{kind}(s: {value}, edit dst: dst.as_mut_slice()'
            lines.append(f'\tif {call})!={len(expected)}: return {i}')
            if expected:
                lines.append(f'\tif not dst.as_slice().eq_at(0,{literal(expected)}): return {i}')
                lines.append(f'\tif {call}.take_mut({len(expected)-1}))!=-1: return {i}')
        lines.append(f'\tif web_nodes_{kind}(s: b"\\xff", edit dst: dst.as_mut_slice())!=-2: return 999')
        tests.append('\n'.join(lines+['\treturn 0\n']))
    return '\n'.join(tests)

def replay(src, cases):
    path=work/'replay.lsrk'
    path.write_text(src+'\n'+cases)
    cmd=[laser,'test',path,'--pilot-fuel','50000000','--native-timeout-ms','3600000','--json']
    result=json.loads(run(*cmd))
    from verified import verified
    verified(result,path)
    assert result['passed']==cases.count('pub fn test_')+src.count('fn test_sc_')>0
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    stage['replay']=result
    print(result,flush=True)
    stage['refused']=[]
    if mode=='mutate':
        folder=work/'mutations'
        folder.mkdir(exist_ok=True)
        (folder/'cases.txt').write_text(cases)
        subprocess.run([sys.executable,'-B','oracle/mutate.py'],check=True)
        return
    if mode in ('replay','quick'): return
    from audit import audit
    stage['mutation_run']='oracle/audit.py, release --lean static library and cc -O3 -ffp-contract=off driver'
    assert not audit(src,cases,work)
    for name,a,b in [('token','need=false','need=true'),('window','s.tail(7)','s.tail(6)'),
                     ('edges','if keyed and name.len','if not keyed and name.len'),
                     ('void anchor','error=reason','error=0'),
                     ('control','events&11','events&3'),
                     ('registry','divViewTextimg','dirViewTextimg'),
                     ('element','space!=0 or (not special','space==0 or (not special'),
                     ('metadata','root!=site','root==site'),
                     ('dataset','order==0','order==1'),
                     ('live','data: b"$image("','data: b"$imAge("'),
                     ('escape','b"&amp;"','b"&AMP;"'),
                     ('editable','id==WEB_NODES_P_EDITABLE or id','id!=WEB_NODES_P_EDITABLE or id'),
                     ('drag','if key and first==i','if key and first!=i'),
                     ('placement','if field==1 and (fragment or root!=site)','if false'),
                     ('printer','if printer>=8:', 'if true:'),
                     ('loading','WEB_NODES_P_LOADING: u32=310','WEB_NODES_P_LOADING: u32=311'),
                     ('copies','if prior.length!=candidate.length','if prior.length==candidate.length'),
                     ('keyed','if p==as_i64(value.len):','if p!=as_i64(value.len):'),
                     ('frame namespace', 'if ns==0 and web_nodes_in(tags: b"iframe exact-preview", tag:) and (id==WEB_NODES_P_SRC or id==WEB_NODES_P_SANDBOX):', 'if ns==0 or web_nodes_in(tags: b"iframe exact-preview", tag:) and (id==WEB_NODES_P_SRC or id==WEB_NODES_P_SANDBOX):'),
                     ('frame property', 'if ns==0 and web_nodes_in(tags: b"iframe exact-preview", tag:) and (id==WEB_NODES_P_SRC or id==WEB_NODES_P_SANDBOX):', 'if ns==0 and web_nodes_in(tags: b"iframe exact-preview", tag:) or (id==WEB_NODES_P_SRC or id==WEB_NODES_P_SANDBOX):'),
                     ('semantic binding','WEB_NODES_P_SEMANTICTAG: u32=33','WEB_NODES_P_SEMANTICTAG: u32=32'),
                     ('input tag', 'if not web_nodes_valid(tag) or not web_nodes_valid(drag) or not web_nodes_valid(haptic): return -2', 'if not web_nodes_valid(tag) and not web_nodes_valid(drag) or not web_nodes_valid(haptic): return -2'),
                     ('input haptic', 'if not web_nodes_valid(tag) or not web_nodes_valid(drag) or not web_nodes_valid(haptic): return -2', 'if not web_nodes_valid(tag) or not web_nodes_valid(drag) and not web_nodes_valid(haptic): return -2'),
                     ('plain key', 'if cast==1: p=web_nodes_match_part(value:, pos: p, part: b")")', 'if true: p=web_nodes_match_part(value:, pos: p, part: b")")'),
                     ('number error', 'if printer==1: valid=ty==2 or (ty==3 and ((bits>>52)&2047)!=2047)', 'if false: valid=ty==2 or (ty==3 and ((bits>>52)&2047)!=2047)'),
                     ('finite','if ((bits>>52)&2047)==2047: return -3','if ((bits>>52)&2047)!=2047: return -3')]:
        
        assert src.count(a)==1,(name,a,src.count(a))
        refused=audit(src.replace(a,b),cases,work)
        assert refused,name
        print('refused',name,refused,flush=True)
        stage['refused'].append(dict(mutation=name,detected=refused))

try:
    source=prepare()
    if mode in ('full','stock'):
        import stock
        stage=report['stock']=dict(commands=[])
        stage['vectors']=stock.capture(work,Path(env['RUST_TREE']),run)
    stage=report['rung2']=dict(commands=[])
    cases=links()
    if mode!='bench':
        import tables, plan
        data=tables.capture(Path(env['RUST_TREE']),work,run,mode)
        cases+=tables.pack(data,literal,stage)
        replay(source,cases)
        stage['plan']=plan.check(work,Path(env['RUST_TREE']),run)
        print(stage['plan'],flush=True)
    if mode in ('full','stock'):
        import early
        stage=report['early']=dict(commands=[])
        stage.update(early.replay(work,run))
    if mode in ('full','linked'):
        stage=report['rung3']=dict(commands=[])
        try:
            print(run(sys.executable,'-B','oracle/adapter/run.py',mode))
        finally:
            if (work/'integration.json').exists():
                stage['suites']=json.loads((work/'integration.json').read_text())
except Exception as error:
    report['failure']=str(error).replace(str(work),'$TMPDIR')
    raise
finally:
    if mode not in ('bench','replay','mutate'): Path(work/(mode+'.json') if mode in ('quick','proof') else 'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
