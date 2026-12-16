"""Small fixed-vector stage before the full family replay in mutate.py."""
from mutate import *

def smoke(name):
    ops=set(families[name])
    # Keep one example of each reply prefix per operation and all boundary
    # packets for the three operations extended in this audit.
    sample={}
    for line in (here/'vectors.tsv').read_text().splitlines():
        op,packet,answer=line.split('\t')
        if int(op) in ops:
            key=line if int(op) in (3,26,27) else (op,answer[:12])
            sample.setdefault(key,line)
    suite=(here/'replay.lsrk').read_text()+packets('\n'.join(sample.values()),256)
    if not ops:
        suite=replay((here/'picker.tsv').read_text())
    prefix='op' if ops else 'picker'
    names=re.findall(r'^pub fn (test_cl_controls_'+prefix+r'_\w+)\(',suite,re.M)
    assert names
    body='\npub fn main() -> u32:\n  facets no_gc, fuel\n'
    body+=''.join(f'  if not {n}(): return 1\n' for n in names)+'  return 0\n'
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        path=Path(tmp)/'smoke.lsrk'
        code=focus(program()+suite+body,ops)
        if 'fn cl_fields_profile(' not in code:
            code=re.sub(r'^from .* import ClProfile\n','',code,flags=re.M)
        path.write_text(code)
        shutil.copy(root/'types.lsrk',tmp)
        if sys.platform=='darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        p=subprocess.run([laser,'run',path.name,'--entry','main'],cwd=tmp,capture_output=True,text=True)
        if p.returncode: print(p.stderr[-500:])
        sys.exit(0 if p.returncode==0 and p.stdout.strip()=='0' else 1)

if __name__=='__main__': smoke(sys.argv[1])
