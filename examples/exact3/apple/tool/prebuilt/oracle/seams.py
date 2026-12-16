"""Compile the original claim and copy functions in isolation with the live overlays."""
from pathlib import Path
import os,shutil,subprocess,sys

source=Path(os.environ['RUST_TREE'])/'apple/tool/src/build'
here=Path('oracle/adapter')

def compare(w,name,n):
    filename=name+'_cases'
    shutil.copy('oracle/'+filename+'.rs',w)
    subprocess.run(['rustc','--edition=2021','-Awarnings','-O',filename+'.rs','-L.','-lstatic=prebuilt','-o',filename],
                   cwd=w,check=True,env=dict(os.environ,PREBUILT_NATIVE=str(w)))
    actual=subprocess.check_output(['./'+filename,str(n)],cwd=w,text=True)
    fixtures,count=map(int,actual.split())
    assert fixtures>0 and count==n
    return dict(command='python3 -B oracle/seams.py '+name+' '+str(n),seed=17,fixtures=fixtures,generated=count)

def claim(w,n):
    s=(source/'publication.rs').read_text()
    claim=s[s.index('pub(super) struct Output'):s.index('impl std::ops::Deref')]
    fmt=next(line.strip() for line in claim.splitlines() if 'format!("resident output' in line)
    (w/'claim_reference.rs').write_text(claim+'pub fn diagnostic(path:&Path,e:&str)->String{'+fmt+'}\n')
    bridge=(here/'bridge.rs').read_text().split('struct Sha256')[0]
    (w/'claim_linked.rs').write_text(bridge+(here/'output.rs').read_text())
    return compare(w,'claim',n)

if __name__=='__main__':
    print(claim(Path(os.environ['TMPDIR']),int(sys.argv[2])))
