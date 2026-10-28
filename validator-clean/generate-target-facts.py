#!/usr/bin/env python3
"""[inferred] Emit target demand reductions and bounded pointwise proof glue.
@ref LLP 0002.003#34-producers — generated proof terms rederive every fact in Lean.
"""
from pathlib import Path
import json
count=len(json.loads(Path('raw/clean/analysis.json').read_text())['blocks'])
batches=(count+15)//16
settings='set_option maxRecDepth 1000000\nset_option maxHeartbeats 0\nset_option Elab.async false\nset_option backward.isDefEq.respectTransparency true\nattribute [local irreducible] BlockData.blocks TargetDemand.proposal\n\n'
for batch,first in enumerate(range(0,count,16)):
 stop=min(first+16,count);name=f'TargetDemandFacts{batch:02}'
 text='import SClean.TargetDemand\n\nnamespace SClean.TargetDemandFacts\n'
 text+='-- @ref LLP 0002.003#34-producers — every local target-use fact is checked from actual instructions.\n'
 text+='set_option maxRecDepth 1000000\nset_option maxHeartbeats 0\nset_option Elab.async false\n\n'
 for index in range(first,stop):text+=f'theorem block_{index:04} : TargetDemand.check {index} = true := by decide +kernel\n'
 text+='\nend SClean.TargetDemandFacts\n';Path('SClean',name+'.lean').write_text(text)
 name=f'TargetDemandChecks{batch:02}'
 text=f'import SClean.TargetDemandFacts{batch:02}\n\nnamespace SClean.{name}\n'
 text+='-- @ref LLP 0002.003#34-producers — bounded cases aggregate checked target demand.\n'+settings
 text+=f'theorem checked (offset : Nat) (bound : offset < {stop-first}) : TargetDemand.check ({first}+offset) = true := by\n'
 text+='  have choices : '+' ∨ '.join(f'offset = {i}' for i in range(stop-first))+' := by omega\n'
 text+='  rcases choices with '+' | '.join('rfl' for _ in range(stop-first))+'\n'
 for index in range(first,stop):text+=f'  · exact TargetDemandFacts.block_{index:04}\n'
 text+='\nend SClean.'+name+'\n';Path('SClean',name+'.lean').write_text(text)
text='\n'.join(f'import SClean.TargetDemandChecks{i:02}' for i in range(batches))+'\n\nnamespace SClean.TargetDemandComplete\n'
text+='-- @ref LLP 0002.003#34-producers — every block has checked target liveness and materialized keys.\n'+settings
text+=f'theorem checked (index : Nat) (bound : index < {count}) : TargetDemand.check index = true := by\n'
text+='  have choices : '+' ∨ '.join(f'index/16 = {i}' for i in range(batches))+' := by omega\n'
text+='  rcases choices with '+' | '.join(f'b{i}' for i in range(batches))+'\n'
for i in range(batches):
 text+=f'  · have same : index = {16*i}+index%16 := by omega\n'
 text+=f'    have checked := TargetDemandChecks{i:02}.checked (index%16) (by omega)\n'
 text+='    simpa only [←same] using checked\n'
text+='\n#print axioms checked\nend SClean.TargetDemandComplete\n';Path('SClean/TargetDemandComplete.lean').write_text(text)
