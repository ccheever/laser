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

# Fail only Metal manifest encoding through the dependency's generated ABI.
# The selected case registers an empty game and expects the manifest bytes.
p=s/'overlay/manifest/src/bridge.rs'
source=p.read_text()
try:
    original=(s/'abi/gm.rs').read_text()
    marker='pub fn gm_call('
    pos=original.index('{',original.index(marker))+1
    (s/'abi/disabled.rs').write_text(original[:pos]+'\nif op==24 {return Err(LaserError::OverflowTrap);}\n'+original[pos:])
    assert source.count('/abi/gm.rs')==1
    p.write_text(source.replace('/abi/gm.rs','/abi/disabled.rs'))
    cmd[-1]='game::tests::seeded_changed_or_missing_game_source_refuses_before_compilation'
    run=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    (s/'manifest-bypass.log').write_text(run.stdout)
    assert run.returncode==101 and 'test result: FAILED' in run.stdout and 'OverflowTrap' in run.stdout,run.stdout
finally:
    p.write_text(source)
