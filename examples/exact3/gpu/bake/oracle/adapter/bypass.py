"""A passing command must have exercised the coordinate adapter."""
import os,subprocess
from pathlib import Path
s=Path(os.environ['S'])
p=s/'overlay/bake/src/coordinate_one.rs'
source=p.read_text()
try:
    p.write_text('pub(super) fn match_coordinate_type(_: &mut Vec<u32>) {}\n'+source[source.index('#[cfg(test)]'):])
    cmd=['cargo','test','--manifest-path',str(s/'overlay/Cargo.toml'),'--offline','--locked','-p','exact-gpu-bake','--features','vulkan','--lib','--','coordinate_one::tests']
    run=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (s/'bypass.log').write_text(run.stdout)
    assert run.returncode!=0 and 'test result: FAILED' in run.stdout and 'assertion' in run.stdout,run.stdout
finally:
    p.write_text(source)
