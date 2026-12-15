import hashlib, json, os, re, shlex, subprocess, sys
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from integrate import collect, execute
from join import join, snapshots
from vectors import clock_suite, suite, digest, unpack, pick, replay
from mutate import mutations, FILES, passed
sys.path.append(str(Path('../oracle').resolve()))
from pins import pins
import shutil

root = Path.cwd()
laser = Path(os.environ['LASER']).resolve()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = target/'sites'
work.mkdir(exist_ok=True, parents=True)
os.environ['TMPDIR'] = str(work)
rust = Path(os.environ.get('RUST_TREE') or os.environ['EXACT3_BASE']).resolve()
pin = os.environ.get('K_PIN') or os.environ.get('LASER_PIN')
if pin:
    # The exported pin identifies this compiler. A shared file can advance
    # while an audit is still using the previous executable.
    os.environ['LASER_COMMIT'] = pin
    port_env=os.environ.pop('KPORT',None)
evidence = dict(**pins(rust,laser),rungs={'1':[], '2':[], '3':[]})

if pin and port_env is not None: os.environ['KPORT']=port_env

def run(r, *args, cwd=work, mutation=False, **counts):
    cmd=shlex.join(list(map(str,args)))
    proc=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    data=proc.stdout
    for key,path in [('LASER',laser),('BUILD',work),('PORT',root),('RUST_TREE',rust)]:
        cmd=cmd.replace(str(path),'$'+key)
    row=dict(command=cmd,exit=proc.returncode,**counts)
    evidence['rungs'][str(r)].append(row)
    if m:=re.search(r'(\d+)/(\d+) CheckIr sites approved|LEAN (\d+)/(\d+)|(\d+)/(\d+) sites Lean-certified',data):
        a,b=[int(x) for x in m.groups() if x]
        row.update(approved=a,residual=b-a)
    m=re.search(r'(\d+)/(\d+) passed',data)
    if m: row.update(passed=int(m[1]),total=int(m[2]))
    if mutation:
        row['refused']=bool(proc.returncode and m and int(m[1])<int(m[2]))
    if (mutation and not row['refused']) or (not mutation and proc.returncode):
        print(data[-4000:])
        row['error']=data[-2000:]
        raise RuntimeError(cmd)
    print(row,flush=True)
    return data

def clock():
    original=(rust/'engine/core-plan/src/sites.rs').read_text()
    start=original.index('pub fn clock_minutes')
    (work/'original.rs').write_text(original[start:original.index('\n}',start)+2])
    (work/'clock.rs').write_bytes(Path('oracle/clock.rs').read_bytes())
    run(2,'rustc','--edition=2021','-O','clock.rs','-L','abi','-lstatic=cpsites')
    if 'bench' in sys.argv:
        print(run(2,'./clock','bench'),end='')
        return
    data=run(2,'./clock')
    assert data==Path('oracle/clock.tsv').read_text()
    return len(data.splitlines())

def extended(src,traces):
    # Cover the remaining distinct reply shapes of the small plans,
    # retaining the original Rust stream within each test case.
    seen=set(traces)
    extra=[t for t in pick((work/'traces').iterdir()) if t not in seen]
    assert extra
    text=src+Path('oracle/replay.lsrk').read_text()
    text+=''.join(replay(t,i) for i,t in enumerate(extra))
    (work/'extra.lsrk').write_text(text)
    run(1,laser,'verify','extra.lsrk','--lean')
    run(2,laser,'test','extra.lsrk',plans=len(extra),replies=sum(len(unpack(t)[1]) for t in extra))
    run(1,laser,'build','extra.lsrk','--target=wasm32','--release','--lean','-o','extra.wasm')
    output=run(2,'node',root/'oracle/wasm.js','extra.wasm',tests=len(extra))
    assert output.strip()==f'{len(extra)} tests passed'

def main():
    evidence['base_snapshots']=snapshots()
    src=join(native=True)
    shutil.copyfile('../types.lsrk',work/'types.lsrk')
    (work/'query.lsrk').write_text(src)
    run(1,laser,'build','query.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libcpsites.a')
    n=clock()
    if not n: return
    traces=[bytes.fromhex(line) for line in Path('oracle/sample.hex').read_text().splitlines()]
    (work/'test.lsrk').write_text(src+suite()+clock_suite())
    run(1,laser,'verify','test.lsrk','--lean')
    private=Path('oracle/private.lsrk').read_text().count('pub fn test_cp_')
    total=private+len(traces)+1
    run(2,laser,'test','test.lsrk',clock=n,plans=len(traces),replies=sum(len(unpack(t)[1]) for t in traces),private=private)
    assert evidence['rungs']['2'][-1]['passed']==total
    run(1,laser,'build','test.lsrk','--target=wasm32','--release','--lean','-o','test.wasm')
    output=run(2,'node',root/'oracle/wasm.js','test.wasm',tests=total)
    assert output.strip()==f'{total} tests passed'
    (work/'fault.lsrk').write_text(Path('clock.lsrk').read_text().replace('hours>=24','hours>24')+clock_suite())
    run(2,laser,'test','fault.lsrk',mutation=True,seed='midnight')
    for label,old in (
        ('component label','cp_sites_component(p:,r:)'),
        ('unrelated label property','key<CP_SITES_STYLE and key!=0 and key!=3 and key!=11'),
    ):
        original='if '+old+': return false'
        vis=Path('visibility.lsrk').read_text()
        assert vis.count(original)==1
        broken=src.replace(vis,vis.replace(original,'if false: return false'))
        (work/'fault.lsrk').write_text(broken+Path('oracle/private.lsrk').read_text())
        run(2,laser,'test','fault.lsrk',mutation=True,seed=label)
    old=Path('visibility.lsrk').read_text()
    bad=''.join(line for line in old.splitlines(keepends=True) if 'base_validate(' not in line)
    assert bad!=old
    (work/'fault.lsrk').write_text(src.replace(old,bad)+Path('oracle/private.lsrk').read_text())
    run(2,laser,'test','fault.lsrk',mutation=True,seed='split UTF-8 key')
    if 'quick' in sys.argv: return
    run(1,'npm','run','check',cwd=root.parents[4],directory='$REPO')
    if (work/'overlay').exists(): shutil.rmtree(work/'overlay')
    # Two mutation workers use their own copies and target files. Cargo
    # retains its configured job count. The two never share an overlay.
    with ThreadPoolExecutor(max_workers=1) as pool:
        faults=pool.submit(list,mutations(FILES,work/'mutations'))
        for mode in ['stock','probe','adapter']:
            execute(rust,work,mode)
        ok=collect(work,evidence)
        for m in faults.result():
            print(m,flush=True)
            evidence['rungs']['2'].append(m)
            ok &= passed(m)
    data=digest(work/'traces')
    extended(src,traces)
    shutil.copy('oracle/replay.rs',work)
    run(2,'rustc','--edition=2021','-O','replay.rs','-L','abi','-lstatic=cpsites')
    observed=run(2,'./replay','traces',**data)
    assert observed.strip()==f"{data['plans']} plans {data['replies']} replies"
    if data!=json.loads(Path('oracle/digest.json').read_text()): raise ValueError('Rust traces changed')
    hashes={hashlib.sha256(f.read_bytes()).digest() for f in (work/'traces').iterdir()}
    assert all(hashlib.sha256(t).digest() in hashes for t in traces)
    if not ok: raise SystemExit(1)

try:
    main()
finally:
    if 'bench' not in sys.argv and 'quick' not in sys.argv:
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
