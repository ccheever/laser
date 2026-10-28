from pathlib import Path
import json
raw=Path('raw/clean')
count=len(json.loads((raw/'analysis.json').read_text())['blocks'])
header='-- @ref LLP 0002.003#34-producers — every block value fact is rederived by the kernel.\nset_option maxRecDepth 1000000\nset_option maxHeartbeats 0\nset_option Elab.async false\n\n'
for first in range(0,count,16):
 batch=first//16
 name=f'BlockFacts{batch:02}'
 text='import SClean.Tables\n\nnamespace SClean.'+name+'\n'+header
 for i in range(first,min(count,first+16)):
  text+=f'theorem block{i:04} : Tables.check (BlockData.blocks[{i}]\'(by decide +kernel)) = true := by decide +kernel\n'
 text+='\nend SClean.'+name+'\n'
 (Path('SClean')/(name+'.lean')).write_text(text)
