import json, os, platform, re, struct, subprocess, sys
from pathlib import Path
from collections import Counter

root=Path.cwd()
out=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'layout-lengths'
out.mkdir(parents=True,exist_ok=True)
os.environ['TMPDIR']=str(out)
rust=Path(os.environ.get('RUST_TREE','.')).resolve()
laser=os.environ['LASER']
e={'exact3_pin':'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f','compiler_pin':(Path(os.environ['KPORT'])/'compiler-pin' if 'KPORT' in os.environ else Path('../oracle/compiler-pin')).read_text().strip(),'host':platform.platform(),'passed':False,'commands':[]}

def run(*args,cwd=root,env=None):
    cmd=list(map(str,args))
    s=' '.join(cmd).replace(laser,'laser').replace(str(out),'$OUT').replace(str(root),'$GROUP').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    e['commands'].append(s)
    p=subprocess.run(cmd,cwd=cwd,env=env,stdout=subprocess.PIPE)
    if p.returncode:
        print(s,p.stdout.decode(errors='replace')[-2000:])
        p.check_returncode()
    return p.stdout

def join():
    files=['../shared.lsrk','../vendor/layout/unit/lib.lsrk',*['../core/'+x+'.lsrk' for x in ['budget','ratio','types','host']],*Path('SOURCES').read_text().split(),'oracle/values.lsrk','oracle/probe.lsrk']
    return '\n'.join(Path(x).read_text() for x in files)

def generate():
    data=run('cargo','build','--offline','--locked','--release','-p','exact-layout','--message-format=json',cwd=rust)
    libs=[Path(f) for a in map(json.loads,data.splitlines()) if a['reason']=='compiler-artifact' for f in a['filenames'] if f.endswith('.rlib')]
    lib=next(Path(f) for a in map(json.loads,data.splitlines()) if a['reason']=='compiler-artifact' and a['target']['name']=='exact_layout' for f in a['filenames'] if f.endswith('.rlib'))
    run('rustc','--edition=2024','-Copt-level=3','-Cpanic=abort','--extern',f'exact_layout={lib}',*[f'-Ldependency={l.parent}' for l in libs],root/'oracle/check.rs','-o',out/'oracle',cwd=rust)
    files=['src/style/tests.rs','src/calculation.rs','tests/style_forms.rs']
    inputs=set()
    for f in files:
        inputs.update(re.findall(r'"([+0-9eE.-]+)"', (rust/'layout/api'/f).read_text()))
    (out/'inputs').write_text('\n'.join(sorted(inputs))+'\n')
    return run(out/'oracle',out/'inputs')

def tests(data):
    tags=Counter()
    chunks=[]
    pos=0
    while pos<len(data):
        n,m,tag=struct.unpack_from('<III',data,pos)
        end=pos+8+4*(n+m)
        assert n<=640 and m<=640 and end<=len(data)
        if tags[tag]%24==0:
            chunks.append([tag,tags[tag],b''])
        chunks[-1][2]+=data[pos:end]
        tags[tag]+=1
        pos=end
    text=Path('oracle/replay.lsrk').read_text()
    for tag,i,chunk in chunks:
        lit=''.join(f'\\x{x:02x}' for x in chunk)
        text+=f'\npub fn test_la_lengths_{tag}_{i}() -> u32:\n\treturn la_lengths_replay(b"{lit}")\n'
    path=out/'replay.lsrk'
    path.write_text(join()+text)
    report=json.loads(run(laser,'test',path,'--json'))
    assert report['ok'] and report['passed']==len(chunks) and set(report['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    e['rung2']=dict(vectors=sum(tags.values()),tags=tags,batches=len(chunks),arms=report['arms'])
    print(e['rung2'],flush=True)

def main():
    src=out/'lengths.lsrk'
    src.write_text(join())
    e['rung1']={}
    for target in ['native64','wasm32']:
        result=json.loads(run(laser,'verify',src,'--target='+target,'--lean','--json'))
        assert result['ok'] and result['lean_certify_ok']
        approved,total=result['lean_approved_sites'],result['lean_total_sites']
        e['rung1'][target]=dict(approved=approved,residual=total-approved)
        flags=['--emit-abi',out,'--static-lib',out/'liblengths.a'] if target=='native64' else ['-o',out/'lengths.wasm']
        run(laser,'build',src,'--target='+target,'--release','--lean',*flags)
    if 'build' in sys.argv: return
    data=generate()
    (out/"vectors").write_bytes(data)
    run("node","oracle/wasm.mjs",out/"lengths.wasm",out/"vectors")
    tests(data)
    path=Path('oracle/vectors.bin')
    if 'refresh' in sys.argv: path.write_bytes(data)
    assert path.read_bytes()==data
    e['passed']=True

try: main()
finally:
    if 'build' not in sys.argv: Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')
