"""Link the driver's text compile protocol for the visual integration tests."""
import shutil
from group_runner import repo, work, run, laser, oracle, rustc, evidence


def prepare():
    shared=repo.parent/'shared'
    driver=repo.parent/'driver'
    latest=max((repo/'../../../base/snapshot').glob('[0-9]*'))
    for name in ['cursor.lsrk','fields.lsrk','text.lsrk']:
        path=driver/'vendor/base'/name
        assert path.read_bytes()==(latest/name).read_bytes()
        shutil.copyfile(path,work/name)
    for p in (repo.parent/'shared.lsrk',shared/'diagnostics.lsrk'):
        shutil.copyfile(p,work/p.name)
    protocol=(shared/'compile_call.lsrk').read_text().replace('pub fn cli_compile_warnings(', 'fn cli_compile_warnings(')
    files=[protocol,'from "diagnostics.lsrk" import cli_diagnostic',
           (driver/'compile.lsrk').read_text(),(driver/'unresolved.lsrk').read_text()]
    lines='\n'.join(files).splitlines()
    headers=[s for s in lines if s.startswith('from ')]
    (work/'visual_driver.lsrk').write_text('\n'.join(headers+[s for s in lines if s not in headers])+'\n')
    run(1,'verify_visual_driver',[laser,'verify','visual_driver.lsrk','--lean'])
    run(1,'build_visual_driver',[laser,'build','visual_driver.lsrk','--release','--lean',
          '--emit-abi','abi','--static-lib','libvisual_driver.a'])
    shutil.copyfile(oracle/'driver.rs',work/'driver_cases.rs')
    shutil.copyfile(oracle/'visual/compile.jsonl',work/'visual.jsonl')
    rustc('driver_cases','driver_cases','-Lnative=.','-lstatic=visual_driver',deps=('serde_json',))
    output=run(2,'visual_driver',['./driver_cases'])
    n=int(output.split()[-1])
    assert n==len((oracle/'visual/compile.jsonl').read_text().splitlines())
    evidence['rungs']['2'][-1]['inputs']=n
