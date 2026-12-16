"""Replay the private adapter's split-field tests without building Rust."""
from mutate import *

def smoke():
    code=adapter_program()+(here/'loan_tests.lsrk').read_text()
    code+='\npub fn main() -> u32:\n  facets no_gc, fuel\n  if test_cl_controls_loans(): return 0\n  return 1\n'
    if 'full' in sys.argv:
        code=code.replace('  if test_cl_controls_loans(): return 0','  if not test_cl_controls_loans(): return 1\n  if test_cl_controls_splits(): return 0')
    code=re.sub(r'^from .* import ClProfile\n','',focus(code,{27}),flags=re.M)
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        path=Path(tmp)/'loans.lsrk'
        path.write_text(code)
        if sys.platform=='darwin': env['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
        p=subprocess.run([laser,'run',path.name,'--entry','main'],cwd=tmp,capture_output=True,text=True)
        if p.returncode: print(p.stderr[-500:])
        assert p.returncode==0 and p.stdout.strip()=='0',p.stdout[-500:]

if __name__=='__main__': smoke()
