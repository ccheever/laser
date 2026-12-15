"""Paired warm CPU frames and process high-water RSS after a full check."""
import csv,hashlib,json,os,random,re,shutil,statistics,subprocess,sys,tempfile
from pathlib import Path

here=Path(__file__).resolve().parent
work=Path(sys.argv[1]).resolve()
tree=Path(os.environ['RUST_TREE']).resolve()
tmp=Path(tempfile.mkdtemp(dir=os.environ['CARGO_TARGET_DIR'],prefix='g2.frames.')).resolve()
print('Logs in',tmp,flush=True)
e=json.loads((work/'evidence.json').read_text())
assert e['compiler']==(os.environ.get('K_PIN') or os.environ['LASER_PIN'])
assert e['exact3']==os.environ['EXACT3_PIN']
digest=lambda path:hashlib.sha256(path.read_bytes()).hexdigest()
assert e['rungs']['3']['archive_sha256']==digest(work/'libg2.a')
assert e['rungs']['1']['source_sha256']==digest(work/'g2.lsrk')
assert e['rustc']==subprocess.check_output(['rustc','--version'],text=True).strip()
assert sys.platform in ['darwin','linux']
abi=tmp/'abi'
abi.mkdir()
assert 'g2_visit' not in (work/'abi/g2.rs').read_text()
subprocess.run(['rustc','--edition=2021','-O','--crate-type=rlib','--crate-name','g2_native',
                work/'abi/g2.rs','-Lnative='+str(work),'-lstatic=g2','-o',abi/'libg2_native.rlib'],check=True)
key='CARGO_ENCODED_RUSTFLAGS'
flags=os.environ[key].split('\x1f') if os.environ.get(key) else os.environ.get('RUSTFLAGS','').split()
os.environ[key]='\x1f'.join(flags+['-L'+str(abi)])
os.environ.pop('G2_VISITS',None)
for arm,source in [('rust',tree),('mixed',work/'overlay')]:
    root=tmp/(arm+'-tree')
    root.mkdir()
    for filename in ['package.json','rust-toolchain.toml']: shutil.copy(source/filename,root)
    for folder in ['game','gpu','apple/world','android/shell']:
        shutil.copytree(source/folder,root/folder,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    crate=root/'game/2d'
    lib=crate/'src/lib.rs'
    if arm=='mixed':
        src,n=re.subn(r'extern crate g2_[0-9a-f]+ as g2;', 'extern crate g2_native as g2;',lib.read_text())
        assert n==1
        lib.write_text(src)
    for fixture in ['lantern_frames','particle_measure']:
        path=Path('game/2d/tests')/fixture/'mod.rs'
        assert digest(root/path)==digest(tree/path)
    probe=crate/'tests/g2_frames.rs'
    assert not probe.exists()
    shutil.copy(here/'frames.rs',probe)
    result=subprocess.run(['cargo','rustc','--offline','--locked','--release','--message-format=json',
                           '-p','exact-game-2d','--test','g2_frames'],cwd=root/'game',
                          stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (tmp/(arm+'.log')).write_text(result.stdout)
    if result.returncode:
        for line in result.stdout.splitlines():
            if not line.startswith('{'): print(line)
            elif json.loads(line)['reason']=='compiler-message': print(json.loads(line)['message']['rendered'])
        result.check_returncode()
    artifacts=[json.loads(l) for l in result.stdout.splitlines() if l.startswith('{')]
    exe,=[a['executable'] for a in artifacts if a.get('executable') and a['target']['name']=='g2_frames']
    shutil.copy(exe,tmp/arm)
    print(arm,digest(tmp/arm),(tmp/arm).stat().st_size,flush=True)

def sample(arm,case):
    packet=tmp/'packet'
    packet.unlink(missing_ok=True)
    log=tmp/'reading'
    with log.open('w') as f:
        with subprocess.Popen([tmp/arm,'--nocapture','--test-threads=1'],cwd=tmp,stdout=f,stderr=f,
                              env=dict(os.environ,FRAME_CASE=case,FRAME_PACKET=str(packet))) as child:
            _,status,usage=os.wait4(child.pid,0)
            child.returncode=os.waitstatus_to_exitcode(status)
    assert child.returncode==0,log.read_text()
    n,ns=map(int,re.search(r'reading (\d+) (\d+)',log.read_text()).groups())
    assert n==10000 and ns>0
    return ns,usage.ru_maxrss*(1024 if sys.platform=='linux' else 1),packet.read_bytes()

def interval(data):
    rng=random.Random(2031)
    boot=sorted(statistics.median(rng.choices(data,k=len(data))) for _ in range(5000))
    return tuple(round(x,2) for x in (statistics.median(data),boot[125],boot[4875]))

with (tmp/'frames.csv').open('w') as f:
    out=csv.writer(f,lineterminator='\n')
    out.writerow(['case','round','first','rust_ns','mixed_ns','repeat_ns','rust_rss','mixed_rss','repeat_rss','packet_sha256'])
    for case in ['empty','full','lantern50','lantern80']:
        expected=None
        readings=[]
        for i in range(24):
            row=[None]*3
            for j in range(3):
                a=(i+j)%3
                ns,rss,packet=sample('mixed' if a==1 else 'rust',case)
                if expected is None: expected=packet
                assert packet==expected and packet,(case,i,j)
                row[a]=(ns,rss)
            if i<3: continue
            readings.append(row)
            out.writerow([case,i,i%3,*[r[0] for r in row],*[r[1] for r in row],hashlib.sha256(packet).hexdigest()])
            f.flush()
        print(case,'medians',[(statistics.median(r[a][0] for r in readings)/10000,statistics.median(r[a][1] for r in readings)) for a in range(3)],
              'relative %',[interval([100*(r[a][0]/r[0][0]-1) for r in readings]) for a in [1,2]],flush=True)
