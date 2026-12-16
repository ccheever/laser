"""Compare two Broad native libraries. Run from the crate directory."""
import hashlib,json,os,platform,statistics,subprocess,sys
from pathlib import Path

def measure(root):
    proc=subprocess.Popen([root/'tree_bench'],stdout=subprocess.PIPE,text=True)
    _,status,usage=os.wait4(proc.pid,0)
    proc.returncode=os.waitstatus_to_exitcode(status)
    assert proc.returncode==0
    ns,visits,checksum=map(int,proc.stdout.read().split())
    return dict(ns=ns,visits=visits,checksum=checksum,
                process_peak_bytes=usage.ru_maxrss*(1 if platform.system()=='Darwin' else 1024))

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def main():
    source=Path(__file__).with_suffix('.rs').resolve()
    working={key:Path(arg).resolve() for key,arg in zip(('before','after'),sys.argv[1:],strict=True)}
    result={'compiler':os.environ.get('K_PIN') or os.environ['LASER_PIN'],
            'rustc':subprocess.check_output(['rustc','--version'],text=True).strip(),
            'host':platform.platform(),'leaves':4096,'queries':512,'driver':sha(source)}
    for name,root in working.items():
        owner=root/'libresident.a'
        flags=['--cfg','resident'] if owner.is_file() and 'pub mod resident' in (root/'bindings.rs').read_text() else []
        subprocess.run(['rustc','--edition=2021','-O',*flags,source,'--extern','group_bridge=libgroup_bridge.rlib',
                        '-Ldependency=.','-o','tree_bench'],cwd=root,check=True)
        result[name]=dict(production=sha(root/'broad.lsrk'),object=sha(root/'group.o'),samples=[])
        if flags: result[name].update(owner=sha(owner),owner_source=sha(root/'resident.lsrk'))
    observed=set()
    for i in range(7):
        for name in (list(working) if i%2==0 else list(reversed(working))):
            record=measure(working[name])
            result[name]['samples'].append(record)
            observed.add((record['visits'],record['checksum']))
    assert len(observed)==1
    for name in working:
        for field in ['ns','process_peak_bytes']:
            result[name]['median_'+field]=statistics.median(s[field] for s in result[name]['samples'])
    print(json.dumps(result,indent=2))

if __name__=='__main__':
    main()
