#!/usr/bin/env python3
"""[inferred] Generate bounded proof glue; no certificate fact is trusted.
@ref LLP 0002.003#34-producers — aggregate exact kernel-checked site facts.
"""
from pathlib import Path
import json
count=len(json.loads(Path('raw/clean/analysis.json').read_text())['blocks'])
settings='set_option maxRecDepth 1000000\nset_option maxHeartbeats 0\nset_option Elab.async false\nset_option backward.isDefEq.respectTransparency true\nattribute [local irreducible] BlockData.blocks\n\n'
for batch,first in enumerate(range(0,count,16)):
 size=min(16,count-first)
 name=f'CertificateChecks{batch:02}'
 text=f'import SClean.BlockFacts{batch:02}\nimport SClean.FlowFacts{batch:02}\nimport SClean.BlockCount\n\nnamespace SClean.{name}\n'
 text+='-- @ref LLP 0002.003#34-producers — bounded proof cases reuse checked values and graph facts.\n'+settings
 for kind,checker,owner in [('values','Tables.check','BlockFacts'),('flow','Flow.check','FlowFacts')]:
  text+=f'theorem {kind} (offset : Nat) (bound : offset < {size}) :\n  {checker} (BlockData.blocks[{first}+offset]\'(by rw [BlockCount.count]; omega)) = true := by\n'
  text+='  have choices : '+' ∨ '.join(f'offset = {i}' for i in range(size))+' := by omega\n'
  text+='  rcases choices with '+' | '.join('rfl' for _ in range(size))+'\n'
  text+='  all_goals first\n'
  for index in range(first,first+size):text+=f'    | exact {owner}{batch:02}.block{index:04}\n'
  text+='\n'
 text+=f'end SClean.{name}\n'
 (Path('SClean')/(name+'.lean')).write_text(text)
text='\n'.join(f'import SClean.CertificateChecks{i:02}' for i in range((count+15)//16))+'\n\nnamespace SClean.CertificateSound\n'
text+='-- @ref LLP 0002.003#34-producers — every concrete block is covered by checked batches.\n'+settings
for kind,checker in [('values','Tables.check'),('flow','Flow.check')]:
 text+=f'theorem {kind} (index : Nat) (bound : index < {count}) :\n  {checker} (BlockData.blocks[index]\'(by rw [BlockCount.count]; exact bound)) = true := by\n'
 text+='  have choices : '+' ∨ '.join(f'index/16 = {i}' for i in range((count+15)//16))+' := by omega\n'
 text+='  rcases choices with '+' | '.join(f'b{i}' for i in range((count+15)//16))+'\n'
 for i in range((count+15)//16):
  text+=f'  · have same : index = {16*i}+index%16 := by omega\n'
  text+=f'    have checked := CertificateChecks{i:02}.{kind} (index%16) (by omega)\n'
  text+='    simpa only [←same] using checked\n'
 text+='\n'
text+='end SClean.CertificateSound\n'
Path('SClean/CertificateSound.lean').write_text(text)
# Split source demand checks so retained reductions cannot accumulate across 135 facts.
for first in range(0,135,16):
 batch=first//16;name=f'DemandFacts{batch:02}'
 text='import SClean.Demand\n\nnamespace SClean.'+name+'\n'
 text+='-- @ref LLP 0002.003#34-producers — kernel-check actual source effects and return-matched edges.\n'
 text+='set_option maxRecDepth 1000000\nset_option maxHeartbeats 0\nset_option Elab.async false\n\n'
 for i in range(first,min(first+16,135)):
  text+=f'theorem chunk{i:03} : Demand.blockCheck {i} = true := by decide +kernel\n'
 text+='\nend SClean.'+name+'\n'
 (Path('SClean')/(name+'.lean')).write_text(text)
text='\n'.join(f'import SClean.DemandFacts{i:02}' for i in range(9))+'\nimport SClean.BlockCount\n\nnamespace SClean.DemandFacts\n'
text+='-- @ref LLP 0002.003#34-producers — check demand graph metadata and every source row chunk.\n'
text+='set_option maxRecDepth 1000000\nset_option maxHeartbeats 0\nset_option Elab.async false\n\n'
text+='theorem frames : Demand.framesCheck = true := by decide +kernel\n'
text+='theorem row_chunks : Demand.proposal.rows.size = 135 := by decide +kernel\n'
text+='theorem block_count : BlockData.blocks.size = 901 := BlockCount.count\n'
text+='\nend SClean.DemandFacts\n'
Path('SClean/DemandFacts.lean').write_text(text)
