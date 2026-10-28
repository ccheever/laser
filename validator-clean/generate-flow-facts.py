#!/usr/bin/env python3
"""[inferred] Propose bounded kernel checks for the complete cleanup block graph.
@ref LLP 0002.003#34-producers — static data is untrusted; Lean recomputes it.
"""
from pathlib import Path
import json
blocks=len(json.loads(Path('raw/clean/analysis.json').read_text())['blocks'])
for first in range(0,blocks,16):
 name=f'FlowFacts{first//16:02}'
 text=f'import SClean.Flow\n\nnamespace SClean.{name}\n'
 text+='-- @ref LLP 0002.003#34-producers — kernel-check every graph and demand boundary.\n'
 text+='set_option maxRecDepth 1000000\nset_option maxHeartbeats 0\nset_option Elab.async false\n\n'
 if first==0:text+='theorem initial : Flow.initial = true := by decide +kernel\n'
 for i in range(first,min(first+16,blocks)):
  text+=f'theorem block{i:04} : Flow.check (BlockData.blocks[{i}]\'(by decide +kernel)) = true := by decide +kernel\n'
 text+=f'\nend SClean.{name}\n'
 (Path('SClean')/(name+'.lean')).write_text(text)
