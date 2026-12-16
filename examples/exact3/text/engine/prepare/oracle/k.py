"""Build the portable library and replay fixed vectors without a Rust checkout."""
import runpy
import section
from groups import members, fragment
from run import here, laser, scratch, run, test

section.folder=here/'prepare/oracle'
plan=runpy.run_path(str(section.folder/'stage.py'))
section.scratch=section.folder/'vectors'
body,counts,_=section.replay(plan)
section.scratch=scratch
source='\n'.join(fragment(here/p) for p in plan['support'])+'\n'
source+='\n'.join(fragment(p) for p in members('prepare'))+'\n'
passed=test(source+body,'cases')
print(section.build(source))
run(laser,'build','cases.lsrk','--target=wasm32','--lean','--release','-o','replay.wasm')
assert int(run('node',section.folder/'wasm.mjs'))==passed
print(counts,passed)
