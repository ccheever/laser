"""Compile and call the same K replay directly for a single source mutation."""
from pathlib import Path
import os, tempfile, subprocess, json
from join import join

def suite(code):
    tests=[line.split('fn ')[1].split('(')[0] for line in code.splitlines() if line.startswith('fn test_')]
    assert tests
    code+='\n@export_abi\npub fn jic_suite() -> u32:\n  facets no_gc, fuel\n'
    for i,name in enumerate(tests,1):
        code+=f'  if not {name}(): return {i}\n'
    code+='  return 0\n'
    return code

def run_replay(code):
    code=suite(code)
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as td:
        Path(td,'cases.lsrk').write_text(code)
        b=json.loads(subprocess.check_output([os.environ['LASER'],'build','cases.lsrk','--lean','--dev','--json'],cwd=td))
        assert b['ok'] and b['verification_mode']=='lean4'
        Path(td,'run.c').write_text(Path('oracle/size.c').read_text()+"""extern unsigned laser_jic_suite(unsigned*);
int main(void) { unsigned n=0; if(laser_jic_suite(&n))return 2; return n?1:size_boundary(); }
""")
        subprocess.run(['cc','-ffp-contract=off','run.c',b['obj_path'],'-o','run','-lm'],cwd=td,check=True)
        return subprocess.run(['./run'],cwd=td).returncode

if __name__=='__main__':
    from cases import cases
    raise SystemExit(run_replay(join()+cases()))
