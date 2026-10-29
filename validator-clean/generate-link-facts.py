#!/usr/bin/env python3
"""[inferred] Generate bounded kernel reductions for return origins.
@ref LLP 0002.003#34-producers — rederive all origin edges and forms in Lean.
"""
from pathlib import Path
for first in range(0,135,16):
 name=f'LinkFacts{first//16:02}'
 text=f'import SClean.Links\n\nnamespace SClean.{name}\n'
 text+='-- @ref LLP 0002.003#34-producers — check each proposed origin chunk in the kernel.\n'
 text+='set_option maxRecDepth 1000000\nset_option maxHeartbeats 0\nset_option Elab.async false\n\n'
 if first==0:text+='theorem initial : Links.initialCheck = true := by decide +kernel\n'
 for index in range(first,min(first+16,135)):
  text+=f'theorem chunk{index:03} : Links.blockCheck {index} = true := by decide +kernel\n'
 text+=f'\nend SClean.{name}\n'
 (Path('SClean')/(name+'.lean')).write_text(text)
