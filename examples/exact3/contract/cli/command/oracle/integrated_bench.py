"""Run after check.sh in the same scratch directory, on the Unix host."""
import os, subprocess, sys, tempfile, time
from pathlib import Path
sys.path.insert(0,str(Path.cwd().parent/'oracle'))
from group_runner import rustc, rust, work, target

deps=('contract_lower','contract_syntax','contract_types','exact_plan',
      'exact_kernel_style','exact_forma','serde_json','sha2','libc','serde','regex')
for name,root in [('matched',rust),('overlay',work/'tree')]:
    src=root/'contract/cli/src/main'
    assert ('k_dispatch::cli_main' in src.with_suffix('.rs').read_text())==(name=='overlay')
    rustc(str(src),name,'--crate-name','contract','-Lnative=.','--cfg','feature="ts-imports"',deps=deps)

def sample(binary):
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        start=time.perf_counter_ns()
        p=subprocess.Popen([binary,'build','--json'],cwd=work,
                           stdout=out,stderr=err,env={**os.environ,'EXACT_ROOT':str(rust)})
        _,status,usage=os.wait4(p.pid,0)
        elapsed=time.perf_counter_ns()-start
        p.returncode=os.waitstatus_to_exitcode(status)
        out.seek(0)
        err.seek(0)
        return (p.returncode,out.read(),err.read()),elapsed,usage.ru_maxrss

paths=[work/'matched',work/'overlay',target/'release/contract',work/'matched']
expected=sample(paths[2])[0]
assert expected[0]==2 and expected[1]
for path in paths:
    assert sample(path)[0]==expected
print('build --json; elapsed_ns peak_rss_host_units for matched overlay cargo repeat_matched')
for i in range(15):
    values=[None]*4
    for idx in ([0,1,2,3] if i%2==0 else [1,0,3,2]):
        output,elapsed,rss=sample(paths[idx])
        assert output==expected
        values[idx]=[elapsed,rss]
    print(*sum(values,[]))
