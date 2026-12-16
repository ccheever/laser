"""Run after check.sh in the same scratch directory, on the Unix host."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, str(Path.cwd().parent/'oracle'))
from group_runner import oracle, rustc, rust, work, target

deps=('contract_lower','contract_syntax','contract_types','exact_plan',
      'exact_kernel_style','exact_forma','serde_json','sha2','libc','serde','regex')
for name,root in [('matched',rust),('overlay',work/'tree')]:
    src=root/'contract/cli/src/main'
    assert ('k_dispatch::cli_main' in src.with_suffix('.rs').read_text())==(name=='overlay')
    rustc(str(src),name,'--crate-name','contract','-Lnative=.', '--cfg','feature="ts-imports"',deps=deps)

paths=[work/'matched',work/'overlay',target/'release/contract',work/'matched']


def measure(label, cwd, args, expected_exit, **env):
    inputs={p.name:p.read_bytes() for p in cwd.iterdir() if p.is_file()}
    child_env={**os.environ,'EXACT_ROOT':str(rust),**env}

    def sample(binary):
        for path in cwd.iterdir():
            if path.name not in inputs:
                if path.is_dir():
                    shutil.rmtree(path)
                else:
                    path.unlink()
        with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
            start=time.perf_counter_ns()
            p=subprocess.Popen([binary,*args],cwd=cwd,stdout=out,stderr=err,env=child_env)
            _,status,usage=os.wait4(p.pid,0)
            elapsed=time.perf_counter_ns()-start
            p.returncode=os.waitstatus_to_exitcode(status)
            out.seek(0)
            err.seek(0)
            files={str(path.relative_to(cwd)):path.read_bytes() for path in cwd.rglob('*') if path.is_file()}
            assert all(files[k]==v for k,v in inputs.items())
            return (p.returncode,out.read(),err.read(),files),elapsed,usage.ru_maxrss

    expected=sample(paths[2])[0]
    assert expected[0]==expected_exit and expected[1],expected[:3]
    if expected_exit==0:
        assert expected[3]['out.plan']
        if 'app.ts' in inputs:
            assert expected[3]['app.ibc']==b'IBC0\x02\x00ok'
    for path in paths:
        assert sample(path)[0]==expected
    print(label,'elapsed_ns peak_rss_host_units for matched overlay cargo repeat_matched')
    for i in range(15):
        values=[None]*4
        for idx in ([0,1,2,3] if i%2==0 else [1,0,3,2]):
            output,elapsed,rss=sample(paths[idx])
            assert output==expected,(label,i,idx)
            values[idx]=[elapsed,rss]
        print(*sum(values,[]))


with tempfile.TemporaryDirectory(dir=work) as name:
    root=Path(name)
    for sub in ('usage','warnings','ts'):
        (root/sub).mkdir()
    measure('usage',root/'usage',['build','--json'],2)
    args=['build','app.contract','--json','-o','out.plan','--map']
    fixture=(rust/'contract/cli/tests/it/build_warnings.rs').read_text()
    source=json.loads(re.search(r'    let source = (".*");',fixture)[1])
    (root/'warnings/app.contract').write_text(source)
    measure('warnings',root/'warnings',args,0)
    driver=root/'tools/bin/exact-ts-build'
    driver.parent.mkdir(parents=True)
    shutil.copy(oracle/'probe_driver.py',driver)
    driver.chmod(0o755)
    shutil.copy(rust/'apps/web-fixture/data/app.contract',root/'ts/app.contract')
    (root/'ts/app.ts').write_text('export function countLetters(text: string): number { return text.length; }\n')
    measure('ts-fixture',root/'ts',args,0,EXACT_TS_TOOLS_DIR=str(root/'tools'))
