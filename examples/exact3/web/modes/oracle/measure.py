from pathlib import Path
import platform,json,subprocess,os,statistics,struct,shlex

def driver(run,work,compare):
    shutil_source=Path('oracle/harvest.rs').read_text()
    (work/'policy.rs').write_text('struct Plan'+shutil_source.split('struct Plan',1)[1].split('fn extra',1)[0])
    (work/'driver.rs').write_text(Path('oracle/driver.rs').read_text())
    args=[]
    if compare:
        bridge=(Path(os.environ['RUST_TREE'])/'plan/kernel-helpers/src/bridge.rs').read_text()
        at=bridge.index('pub fn pinned(')
        (work/'pinned.rs').write_text(bridge[at:bridge.index('\n}',at)+2])
        data=bytearray(120)
        struct.pack_into('<II',data,0,120,2)
        struct.pack_into('<II',data,112,128,1)
        data.extend(struct.pack('<IIIII',136,141,0,1,1)+b'a'+struct.pack('<I',3)+b'x|y')
        (work/'axis.bin').write_bytes(data)
        raw=run('cargo','build','--offline','--locked','-p','serde_json','--message-format=json',
                '--manifest-path',Path(os.environ['RUST_TREE'])/'Cargo.toml','--target-dir',work/'json-target')
        libs=set()
        for line in raw.splitlines():
            item=json.loads(line)
            for file in item.get('filenames',[]):
                if file.endswith('.rlib'):
                    libs.add(str(Path(file).parent))
                    if item['target']['name']=='serde_json': serde=file
        args=['--cfg','compare','--extern','serde_json='+serde]+[a for d in sorted(libs) for a in ('-L',d)]
    run('rustc','--edition=2021','-O',work/'driver.rs','-L',work,'-lstatic=webmodes',*args,'-o',work/'driver')
    if compare:
        total,invalid,refused,literal=map(int,run(work/'driver','generated').split())
        assert total>=1000000 and invalid and refused and literal
        return dict(entries=["attribute","turn","setter","token","initial","paint","folded","compose","bridge","leaf"],per_entry=total,invalid_utf8=invalid,turn_errors=refused,literal_setters=literal,seed='354217ab')

def bench(run,work):
    driver(run,work,False)
    pairs=[]
    for i in range(9):
        pair={}
        for lang in (['rust','k'] if i%2==0 else ['k','rust']):
            process=subprocess.Popen([work/'driver',lang],stdout=subprocess.PIPE,text=True)
            pid,status,usage=os.wait4(process.pid,0)
            process.returncode=os.waitstatus_to_exitcode(status) if hasattr(os,'waitstatus_to_exitcode') else status
            assert process.returncode==0
            ns,count=map(int,process.stdout.read().split())
            pair[lang]=dict(ns=ns,bytes=count,peak_rss_bytes=usage.ru_maxrss*(1 if platform.system()=='Darwin' else 1024))
        assert pair['rust']['bytes']==pair['k']['bytes']
        pairs.append(pair)
    result=dict(workload='200000 owned HTML attributes',host=platform.platform(),rustc=run('rustc','--version').strip(),compiler_pin=os.environ['K_PIN'],samples=pairs)
    print(json.dumps(result,indent=2))
    Path('baseline.json').write_text(json.dumps(result,indent=2)+'\n')
