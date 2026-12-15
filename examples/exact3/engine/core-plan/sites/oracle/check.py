import hashlib, json, os, platform, re, shlex, subprocess, sys
from pathlib import Path
from resource import getrusage, RUSAGE_CHILDREN

root = Path.cwd()
laser = Path(os.environ['LASER']).resolve()
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
work = target/'sites'
work.mkdir(exist_ok=True, parents=True)
os.environ['TMPDIR'] = str(work)
rust = Path(os.environ['RUST_TREE']).resolve()
evidence = dict(host=platform.platform(), exact3=os.environ['EXACT3_PIN'],
                compiler=subprocess.check_output(['git','-C',laser.parent,'rev-parse','HEAD'],text=True).strip(),
                binary_sha256=hashlib.sha256(laser.read_bytes()).hexdigest(),
                rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),
                rungs={'1':[], '2':[], '3':[]})

def run(r, *args, cwd=work, mutation=False, **counts):
    cmd=shlex.join(list(map(str,args)))
    proc=subprocess.run(args,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    data=proc.stdout
    for key,path in [('LASER',laser),('BUILD',work),('PORT',root),('RUST_TREE',rust)]:
        cmd=cmd.replace(str(path),'$'+key)
    row=dict(command=cmd,exit=proc.returncode,**counts)
    evidence['rungs'][str(r)].append(row)
    if m:=re.search(r'(\d+)/(\d+) CheckIr sites approved|LEAN (\d+)/(\d+)',data):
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
    replay='\n@export_abi\npub fn test_cp_sites_clock() -> bool:\n'
    for line in data.splitlines():
        s,want=line.split('\t')
        text=''.join('\\x%02x'%i for i in s.encode())
        replay+=f'\tif cp_clock_minutes(b"{text}")!={want}: return false\n'
    return replay+'\treturn true\n',len(data.splitlines())

def main():
    from join import join
    src=join()
    (work/'query.lsrk').write_text(src)
    run(1,laser,'build','query.lsrk','--release','--lean','--emit-abi','abi','--static-lib','abi/libcpsites.a')
    result=clock()
    if not result: return
    replay,n=result
    (work/'test.lsrk').write_text(src+replay)
    run(2,laser,'test','test.lsrk',vectors=n)
    (work/'fault.lsrk').write_text(Path('clock.lsrk').read_text().replace('hours>=24','hours>24')+replay)
    run(2,laser,'test','fault.lsrk',mutation=True,seed='midnight')

try:
    main()
finally:
    if 'bench' not in sys.argv:
        Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
