"""Smallest replay for the guarded write inside a nested heading."""
from mutate import *

def capacity():
    assert sys.argv[1]=='headings'
    test=(here/'heading_limits.lsrk').read_text()
    main='\npub fn main() -> u32:\n  facets no_gc, fuel\n  if test_cl_controls_heading_capacity(): return 0\n  return 1\n'
    code=focus(program()+test+main,{27})
    code=re.sub(r'^from .* import ClProfile\n','',code,flags=re.M)
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        path=Path(tmp)/'capacity.lsrk'
        path.write_text(code)
        if sys.platform=='darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        p=subprocess.run([laser,'run',path.name,'--entry','main'],cwd=tmp,capture_output=True,text=True)
        if p.returncode: print(p.stderr[-500:])
        sys.exit(0 if p.returncode==0 and p.stdout.strip()=='0' else 1)

if __name__=='__main__': capacity()
