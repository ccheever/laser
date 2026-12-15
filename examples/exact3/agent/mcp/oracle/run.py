"""Rebuild the ports and exercise real Rust sessions and the CLI consumer."""
import gzip
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys

import generated
import vectors
import boundaries
import mutate
from join import join, audit

root = Path.cwd()
work = Path(os.environ['TMPDIR']).resolve()
rust = Path(os.environ.get('RUST_TREE', '.')).resolve()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
laser = os.environ['LASER']
os.environ['S'] = str(work)
os.environ.pop('MCP_TRACE', None)
mode = sys.argv[1] if len(sys.argv)>1 else 'all'
compiler = os.environ.get('K_PIN') or os.environ.get('LASER_PIN')
if mode == 'all' and not compiler:
    raise SystemExit('supply the Laser compiler revision in K_PIN or LASER_PIN')
e = dict(compiler=compiler, exact3=os.environ.get('EXACT3_PIN'),
         host=platform.platform(), rungs={'1':[], '2':[], '3':[]})
evidence=work/'evidence.json'

def save():
    if mode == 'all':
        evidence.write_text(json.dumps(e,indent=2)+'\n')

def run(level,*cmd,cwd=work,mutation=None,stdin=None,skip=None):
    cmd=list(map(str,cmd))
    p=subprocess.run(cmd,cwd=cwd,text=True,capture_output=True,input=stdin)
    log=p.stdout+p.stderr
    short=' '.join(cmd).replace(laser,'laser').replace(str(root),'.').replace(str(work),'$WORK').replace(str(rust),'$RUST_TREE').replace(str(target),'$CARGO_TARGET_DIR')
    row=dict(command=short,exit=p.returncode)
    if cwd==root: row['cwd']='.'
    if cwd==work/'empty': row['cwd']='$WORK/empty'
    if cwd==rust: row['cwd']='$RUST_TREE'
    if cwd==work/'overlay': row['cwd']='$WORK/overlay'
    if mutation: row['mutation']=mutation
    row['counts']=[x.split(' in ')[0] for x in log.splitlines() if x.startswith(('3-arm','test result:','matched ','replayed ','capture '))]
    e['rungs'][str(level)].append(row)
    ok=p.returncode==0 if not mutation else p.returncode!=0 and 'FAIL test_' in log
    if isinstance(mutation,list):
        failures=[s.strip() for s in log.splitlines() if 'FAIL test_' in s]
        expected=[f'FAIL test_mut_{n}: pilot=Ok(0) arm1=`test_mut_{n} 0 0` arm2=`test_mut_{n} 0 0`'
                  for n in mutation]
        ok=p.returncode!=0 and sorted(failures)==sorted(expected)
        row['negative_tests']=len(failures)
    if skip:
        # Compile errors, timeouts and an empty test selection prove nothing.
        failed=re.findall(r'^test (\S+) \.\.\. FAILED$',p.stdout,re.M)
        ok=(p.returncode==101 and 'test result: FAILED.' in p.stdout
            and bool(failed) and set(failed)<=skip[1])
        row.update(skip=skip[0],failed_tests=failed,refused=ok)
    if not ok:
        if cmd[0]==str(work/'generated'):
            print(log,file=sys.stderr)
        row['output']=log[-1600:]
        (work/'failed.log').write_text(log)
    if mutation:
        row['refused']=ok
        row['failures']=[s.strip()[:95] for s in log.splitlines() if 'FAIL test_' in s]
    print(short[:95],('batch' if isinstance(mutation,list) else mutation or ''),*row['counts'],flush=True)
    save()
    if not ok: raise SystemExit(log[-3000:] or f'Unexpected exit {p.returncode} for {mutation}')
    return p.stdout

def operation():
    vendor=root/'vendor/operation'
    def source(files):
        return '\n'.join((vendor/(x+'.lsrk')).read_text() for x in files.split())
    (work/'table.lsrk').write_text(source('sha256 schema'))
    run(1,laser,'build','table.lsrk','--lean','--release','--emit-abi','gen')
    run(1,'clang','-O3','-ffp-contract=off','-Igen','gen/table.c',vendor/'table.c','-o','table')
    constants=run(1,'./table','types.rs',stdin=(vendor/'operation.json').read_text())
    (work/'constants.lsrk').write_text(constants)
    base=''.join((root/'vendor/base/004'/(name+'.lsrk')).read_text() for name in ['text','codec'])
    joined=constants+base.replace('pub fn base_', 'fn base_').replace('@export_abi\n','')+source('receipt sha256 wire form snapshot evaluate agent bridge')
    (work/'operation.lsrk').write_text(joined.replace('base_', 'op_base_'))
    e['audit']['operation']=audit((work/'operation.lsrk').read_text())
    run(1,laser,'build','operation.lsrk','--release','--lean','--emit-abi','integration','--static-lib','liboperation.a')

def mcp_executable(artifacts):
    return next(row['executable'] for row in map(json.loads,artifacts.splitlines())
                if row.get('executable') and row['target']['name']=='exact-agent-mcp')

def harvest():
    (work/'empty').mkdir(exist_ok=True)
    artifacts=run(2,'cargo','build','--offline','--locked','-p','exact-agent-mcp','--message-format=json',cwd=rust)
    executable=mcp_executable(artifacts)
    os.environ['MCP_EXECUTABLE']=executable
    run(2,'python3',root/'oracle/process.py','capture')
    libs={}
    deps=work/'deps'
    deps.mkdir(exist_ok=True)
    for link in deps.iterdir():
        if link.is_symlink(): link.unlink()
    for row in map(json.loads,artifacts.splitlines()):
        for f in row.get('filenames',[]):
            if f.endswith('.rlib'): libs[row['target']['name']]=f
            if f.endswith(('.rlib','.so','.dylib')):
                link=deps/Path(f).name
                if link.is_symlink(): link.unlink()
                link.symlink_to(f)
    # The build-script and target versions may share a package name.
    # Select target artifacts using the same profile as the MCP library.
    rows=list(map(json.loads,artifacts.splitlines()))
    mcp=next(r for r in rows if r.get('target',{}).get('name')=='exact_agent_mcp'
             and r.get('reason')=='compiler-artifact')
    for row in rows:
        for f in row.get('filenames',[]):
            if f.endswith('.rlib') and row['profile']['debuginfo']==mcp['profile']['debuginfo']:
                libs[row['target']['name']]=f
    version=mcp['package_id'].split('#')[-1].split('@')[-1]
    run(2,'python3',root/'oracle/overlay.py')
    output=generated.compare(run,root,rust,work,libs,deps,version)
    e['generated']={}
    for line in output.splitlines():
        match=re.fullmatch(r'matched (\d+) generated (\w+) inputs seed=(0x[0-9a-f]+)',line)
        assert match,line
        count,family,seed=match.groups()
        assert int(count)>=1_000_000
        e['generated'][family]=dict(count=int(count),seed=seed)
    assert set(e['generated'])=={'jsonrpc','stdio','argv','context','cursor'}
    def compile_rs(src,*args):
        run(2,'rustc','--edition=2021',src,'-L','dependency='+str(deps),
            '--extern','contract='+libs['contract'],'--extern','serde_json='+libs['serde_json'],
            '--extern','exact_operation='+libs['exact_operation'],*args,cwd=rust)
    compile_rs(root/'oracle/ref.rs','--extern','exact_agent_mcp='+libs['exact_agent_mcp'],'-o',work/'ref')
    empty=work/'empty'
    raw=run(2,work/'ref',cwd=empty)
    assert raw==Path('oracle/vectors.txt').read_text()
    compile_rs(root/'oracle/errors.rs','--extern','exact_agent_mcp='+libs['exact_agent_mcp'],'-o',work/'errors')
    errors=run(2,work/'errors',cwd=empty)
    assert errors==Path('oracle/errors.jsonl').read_text()
    (work/'errors.jsonl').write_text(errors)
    compile_rs(root/'oracle/refusals.rs','--extern','exact_agent_mcp='+libs['exact_agent_mcp'],'-o',work/'refusals')
    refusals=run(2,work/'refusals',cwd=empty)
    assert refusals==Path('oracle/refusals.jsonl').read_text()
    e['refusal_cases']=len(refusals.splitlines())
    compile_rs(root/'oracle/harvest.rs','--crate-type=rlib','--extern','stock='+libs['exact_agent_mcp'],'-o',work/'libharvest.rlib')
    os.environ['CARGO_MANIFEST_DIR']=str(rust/'agent/mcp')
    binary='CARGO_BIN_EXE_exact-agent-mcp'
    os.environ[binary]=executable
    os.environ['MCP_REF']=str(work/'ref.jsonl')
    (work/'ref.jsonl').write_text('')
    files=sorted([*(rust/'agent/mcp/tests').glob('*.rs'),root/'oracle/extra.rs'],key=lambda x:x.name)
    stock=[]
    for f in files:
        before=len(vectors.load(work/'ref.jsonl'))
        compile_rs(f,'--test','--extern','exact_agent_mcp='+str(work/'libharvest.rlib'),'-o',work/f.stem)
        run(2,work/f.stem,'--test-threads=1',cwd=rust)
        if f.parent==rust/'agent/mcp/tests':
            stock.extend(vectors.load(work/'ref.jsonl')[before:])
    streams=[r for r in stock if len(r)==3]
    e['vectors']=dict(stock_calls=len(stock)-len(streams),streams=len(streams),
                      stream_replies=sum(len(r[2].splitlines()) for r in streams),
                      supplemental=len(vectors.load(work/'ref.jsonl'))-len(stock))
    del os.environ[binary],os.environ['CARGO_MANIFEST_DIR']
    return vectors.load(work/'ref.jsonl'),raw

def replay(ref,raw):
    packets=vectors.frozen(ref)
    tests=list(vectors.tests(packets))
    formats=0
    rejected=0
    for case in vectors.load(work/'errors.jsonl'):
        if len(case)==1:
            formats+=1
            call=f'mcp_rendered(tag: {formats}, expected: {vectors.literal(case[0])})'
        else:
            rejected+=1
            call=f'mcp_rejected(line: {vectors.literal(case[0])}, expected: {vectors.literal(case[1])})'
        tests.append(f'\npub fn test_mcp_{len(tests)}() -> bool:\n\treturn {call}\n')
    assert formats and rejected
    support=Path('oracle/replay.lsrk').read_text()
    limits='\npub fn test_mcp_limits() -> bool:\n'
    for line in raw.splitlines():
        listing,n,expected=line.split()
        limits+=f'\tif mcp_limit(listing: {listing}, n: {n})!={expected}: return false\n'
    limits+='\treturn true\n'
    e['vectors'].update(limit_cases=len(raw.splitlines()),displays=formats,malformed=rejected,replayed=len(packets))
    (work/'cases.lsrk').write_text(body+support+limits+''.join(tests))
    edges=Path('oracle/edges.lsrk').read_text()+boundaries.cases()
    with (work/'cases.lsrk').open('a') as f: f.write(edges)
    e['audit']['cases']=audit((work/'cases.lsrk').read_text(),1048576)
    expected=sum(line.startswith('pub fn test_') for line in (work/'cases.lsrk').read_text().splitlines())
    run(2,laser,'test','cases.lsrk')
    assert any(f'{expected}/{expected} passed' in s for s in e['rungs']['2'][-1]['counts'])
    run(2,laser,'build','cases.lsrk','--release','--lean','--target=wasm32','-o','cases.wasm',
        '--wasm-ld-arg','-zstack-size=1048576')
    run(2,'node',root/'oracle/wasm.js')
    assert e['rungs']['2'][-1]['counts']==[f'matched {expected} Wasm tests']
    run(2,'python3','-B','oracle/fault.py','--coverage',cwd=root)
    e['mutations']=0
    for line in Path('oracle/mutations').read_text().splitlines():
        before,after=line.split('|')
        code=Path('limits.lsrk').read_text()
        assert before in code
        (work/'mut.lsrk').write_text(code.replace(before,after,1)+limits)
        run(2,laser,'test','mut.lsrk',mutation=before)
        e['mutations']+=1
    mutants,names=mutate.batch(body,support,tests)
    (work/'mut.lsrk').write_text(mutants)
    run(2,laser,'test','mut.lsrk',mutation=names)
    e['mutations']+=len(names)
    save()

def integrate(ref):
    run(3,'python3',root/'oracle/overlay.py')
    overlay=work/'overlay'
    trace=work/'actual.jsonl'
    trace.write_text('')
    os.environ['MCP_TRACE']=str(trace)
    positive=run(3,'cargo','test','--offline','--locked','--no-fail-fast','-p','exact-agent-mcp','--','--test-threads=1',cwd=overlay)
    del os.environ['MCP_TRACE']
    # Resolve the overlay executable separately from the stock build.
    artifacts=run(3,'cargo','build','--offline','--locked','-p','exact-agent-mcp','--message-format=json',cwd=overlay)
    os.environ['MCP_EXECUTABLE']=mcp_executable(artifacts)
    run(3,'python3',root/'oracle/process.py','matched')
    records=vectors.load(trace)
    assert [r[1:] for r in records if r[0]=='step']==json.loads(gzip.decompress(Path('oracle/steps.json.gz').read_bytes()))
    packets=vectors.compare(ref,records)
    assert packets==vectors.frozen(ref)
    e['live']=dict(compared=len(packets),step_calls=sum(v[0]=='step' for v in records))
    print('matched',len(packets),'live replies including state and audit tails on handle_line',flush=True)
    run(3,'cargo','test','--offline','--locked','-p','exact-cli','--test','dev_preflight','--','--test-threads=1',cwd=overlay)
    # R9. Rebuild each deliberately damaged overlay separately and replay
    # real Cargo integration tests. Restore the sources even on a survivor.
    passed=set(re.findall(r'^test (\S+) \.\.\. ok$',positive,re.M))
    src=overlay/'agent/mcp/src'
    for name,path,signature,early,suites in [
        ('frame',src/'lib.rs','fn frame(&mut self, line: &[u8], stream: bool) -> Option<String> {',
         'return None;', ['mcp','dev_preflight']),
        ('cli',src/'bin/exact_agent_mcp.rs','fn main() -> ExitCode {',
         'return ExitCode::SUCCESS;', ['eval']),
    ]:
        original=path.read_text()
        assert original.count(signature)==1 and not path.is_symlink()
        try:
            path.write_text(original.replace(signature,signature+' '+early))
            args=[arg for suite in suites for arg in ('--test',suite)]
            out=run(3,'cargo','test','--offline','--locked','--no-fail-fast','-p','exact-agent-mcp',
                    *args,'--','--test-threads=1',cwd=overlay,skip=(name,passed))
            assert out.count('test result: FAILED.')==len(suites)
        finally:
            path.write_text(original)
    # Leave a working binary in scratch even for callers reusing the target.
    artifacts=run(3,'cargo','build','--offline','--locked','-p','exact-agent-mcp','--message-format=json',cwd=overlay)
    os.environ['MCP_EXECUTABLE']=mcp_executable(artifacts)
    run(3,'python3',root/'oracle/process.py','matched')
    save()

body=join()
e['audit']=dict(mcp=audit(body))
if mode=='all':
    e['rustc']=run(1,'rustc','--version').strip()
    channel=next(line.split('"')[1] for line in (rust/'rust-toolchain.toml').read_text().splitlines()
                 if line.strip().startswith('channel'))
    assert e['exact3'] and e['rustc'].split()[1]==channel, (e['rustc'],channel)
    e['compiler_binary_sha256']=hashlib.sha256(Path(laser).read_bytes()).hexdigest()
e['k_sha256']=hashlib.sha256(body.encode()).hexdigest()
(work/'mcp.lsrk').write_text(body)
v=json.loads(run(1,laser,'verify','mcp.lsrk','--lean','--json'))
e['lean']=dict(approved=v['lean_approved_sites'],residual=v['lean_total_sites']-v['lean_approved_sites'],
               functions=v['total_fns'],fully_verified=v['verified_fns'])
run(1,laser,'build','mcp.lsrk','--release','--lean','--emit-abi','abi','--static-lib','libmcp.a')
if mode=='bench':
    subprocess.run([sys.executable,'oracle/bench.py'],check=True)
    sys.exit()
run(1,laser,'build','mcp.lsrk','--release','--lean','--target=wasm32','-o','mcp.wasm')
operation()
if mode=='k':sys.exit()
if mode!='all':raise SystemExit('expected k, bench, or no argument')
ref,raw=harvest()
replay(ref,raw)
integrate(ref)
print('evidence', evidence, flush=True)
