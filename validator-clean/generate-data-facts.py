#!/usr/bin/env python3
"""[inferred] Propose proof text for checked data/origin and pure-form facts.
@ref LLP 0002.003#34-producers — all propositions are reduced again by Lean's kernel.
"""
from pathlib import Path
settings='set_option maxRecDepth 1000000\nset_option maxHeartbeats 0\nset_option Elab.async false\n\n'
facts=[('source',i) for i in range(135)]+[('target',i) for i in range(57)]
for first in range(0,len(facts),32):
 name=f'DataDemandFacts{first//32:02}';text='import SClean.DataDemand\n\nnamespace SClean.DataDemandFacts\n'
 text+='-- @ref LLP 0002.003#34-producers — kernel-check disjoint scalar and link-origin demand.\n'+settings
 for kind,i in facts[first:first+32]:text+=f'theorem {kind}_{i:03} : DataDemand.{kind}Check {i} = true := by decide +kernel\n'
 text+='\nend SClean.DataDemandFacts\n';Path('SClean',name+'.lean').write_text(text)
for first in range(0,141,16):
 name=f'PureFormsFacts{first//16:02}';text='import SClean.PureForms\n\nnamespace SClean.PureFormsFacts\n'
 text+='-- @ref LLP 0002.003#34-producers — check actual pure compiler metadata at every image position.\n'+settings
 for i in range(first,min(141,first+16)):text+=f'theorem chunk_{i:03} : PureForms.blockCheck {i} = true := by decide +kernel\n'
 text+='\nend SClean.PureFormsFacts\n';Path('SClean',name+'.lean').write_text(text)
