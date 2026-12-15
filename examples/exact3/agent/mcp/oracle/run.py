from pathlib import Path
import json, os, platform, subprocess, sys

root = Path.cwd()
work = Path(os.environ['TMPDIR']).resolve()
rust = Path(os.environ['RUST_TREE']).resolve()
laser = os.environ['LASER']
e = dict(compiler='dc92ac9bdf9c69cb80b57c2959c232341494323a',
         exact3='fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
         host=platform.platform(), rungs={'1':[], '2':[], '3':[]})
os.environ['S']=str(work)
def save():
    Path('evidence.json').write_text(json.dumps(e,indent=2)+'\n')

def run(level,*cmd,cwd=work,mutation=False):
    cmd=list(map(str,cmd))
    p=subprocess.run(cmd,cwd=cwd,text=True,capture_output=True)
    log=p.stdout+p.stderr
    short=' '.join(cmd).replace(laser,'laser').replace(str(root),'.').replace(str(work),'$WORK').replace(str(rust),'$RUST_TREE').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR')
    row=dict(command=short,exit=p.returncode)
    if mutation: row['expected']='test failure'
    row['counts']=[x.split(' in ')[0] for x in log.splitlines() if x.startswith(('3-arm','test result:','matched ','replayed '))]
    e['rungs'][str(level)].append(row)
    ok=p.returncode==0 if not mutation else p.returncode!=0 and 'FAIL test_' in log
    if not ok: row['output']=log[-1600:]
    print(short[:95],*row['counts'],flush=True)
    save()
    if not ok: raise SystemExit(log[-3000:])
    return p.stdout

def join():
    sources=[Path(x+'.lsrk').read_text() for x in Path('order').read_text().split()]
    # Do not export duplicate copies of the operation ABI when linked together.
    return '\n'.join(line.replace('pub fn op_', 'fn op_') for src in sources
                     for line in src.splitlines() if not line.startswith('from '))+'\n'

body=join()
(work/'mcp.lsrk').write_text(body)
v=json.loads(run(1,laser,'verify','mcp.lsrk','--lean','--json'))
e['lean']=dict(approved=v['lean_approved_sites'],residual=v['lean_total_sites']-v['lean_approved_sites'],functions=v['verified_fns'])
run(1,laser,'build','mcp.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libmcp.a')
if 'k' in sys.argv:
    run(1,laser,'build','mcp.lsrk','--release','--lean','--target=wasm32','-o','mcp.wasm')
    sys.exit()
artifacts=run(2,'cargo','build','--offline','--locked','--lib','-p','exact-agent-mcp','--message-format=json',cwd=rust)
libs={}
for row in map(json.loads,artifacts.splitlines()):
    for f in row.get('filenames',[]):
        if f.endswith('.rlib'): libs[row['target']['name']]=f
deps=work/'deps'
deps.mkdir(exist_ok=True)
for row in map(json.loads,artifacts.splitlines()):
    for f in row.get('filenames',[]):
        if f.endswith(('.rlib','.so','.dylib')):
            link=deps/Path(f).name
            if not link.is_symlink(): link.symlink_to(f)
run(2,'rustc','--edition=2021',root/'oracle/ref.rs','-L','dependency='+str(deps),
    '--extern','exact_agent_mcp='+libs['exact_agent_mcp'],'--extern','serde_json='+libs['serde_json'],'-o',work/'ref',cwd=rust)
vectors=run(2,'./ref')
Path('oracle/vectors.txt').write_text(vectors)
test='\npub fn test_mcp_limits() -> bool:\n'
for line in vectors.splitlines():
    listing,n,expected=line.split()
    test+=f'\tif mcp_limit(listing: {listing}, n: {n})!={expected}: return false\n'
test+='\treturn true\n'
e['vectors']=len(vectors.splitlines())
(work/'cases.lsrk').write_text(body+test)
run(2,laser,'test','cases.lsrk')
run(2,laser,'build','cases.lsrk','--release','--lean','--target=wasm32','-o','cases.wasm')
run(2,'node',root/'oracle/wasm.js')
mutations=Path('oracle/mutations').read_text().splitlines()
for line in mutations:
    before,after=line.split('|')
    assert before in body
    (work/'mut.lsrk').write_text(body.replace(before,after,1)+test)
    run(2,laser,'test','mut.lsrk',mutation=True)
e['mutations']=len(mutations)
save()
