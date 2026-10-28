#!/usr/bin/env python3
"""[inferred] Kernel-check every retained source store and absence of new stores.
@ref LLP 0002.003#34-producers — write-schedule facts are derived from typed images.
"""
from pathlib import Path
for first in range(0,141,16):
 name=f'SafetyFacts{first//16:02}'
 text=f'import SClean.SafetyShape\n\nnamespace SClean.{name}\n'
 text+='-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact kernel write-schedule checks.\n'
 text+='set_option maxRecDepth 1000000\nset_option maxHeartbeats 0\nset_option Elab.async false\n\n'
 for index in range(first,min(first+16,141)):
  text+=f'theorem chunk{index:03} : SafetyShape.blockCheck {index} = true := by decide +kernel\n'
 text+=f'\nend SClean.{name}\n'
 (Path('SClean')/(name+'.lean')).write_text(text)
