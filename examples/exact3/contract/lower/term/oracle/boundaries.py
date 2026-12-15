"""Check executable mutations where condition sampling alone is weak."""
from pathlib import Path
import os, subprocess, sys
from join import library, src

cases = [
    ('inputs', 'p[d+3]==0', 'p[d+3]!=0', 'panel_chain'),
    ('coverage', 'if i==8: width=8', 'if i==8: width=7', 'empty_region_counts'),
    ('graph', 'if result<high: return CL_TERM_MAX', 'if result<high: return result', 'product_halves'),
    ('limit', 'steps<=CL_TERMINATION_LIST_STEP_LIMIT','steps<CL_TERMINATION_LIST_STEP_LIMIT', 'admission_edge'),
]
def check(work):
    work.mkdir(exist_ok=True,parents=True)
    source = library()
    results = []
    for file,before,after,test in cases:
        assert source.count(before)==1
        extra = (src/'oracle/private.lsrk').read_text()
        if file=='limit':
            extra = '''
pub fn test_cl_term_admission_edge() -> bool:
  return cl_termination_site_bound_holds_for_all_admitted_values(tag: 0, steps: 65536)
'''
        path = work/(file+'.lsrk')
        path.write_text(source.replace(before,after)+extra)
        run = subprocess.run([os.environ['LASER'],'test',path.name],cwd=work,text=True,
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        path.with_suffix('.log').write_text(run.stdout)
        assert run.returncode!=0 and 'FAIL test_cl_term_'+test in run.stdout,run.stdout[-600:]
        results.append([file,before,after,test])
        print('refused',file,flush=True)
    return results

if __name__=='__main__':
    check(Path(sys.argv[1]))
