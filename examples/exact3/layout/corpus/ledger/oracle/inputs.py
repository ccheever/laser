from group import join, production
imports=join(['vendor/base/'+m+'.lsrk' for m in ['fields','cursor','number','text','radix','pull']]+[
    'shared.lsrk','frames/ranges.lsrk','frames/geometry.lsrk','frames/box_page.lsrk',
    'captures/vendor/base/digest.lsrk','captures/captures.lsrk',
    'generator/vendor/base/table.lsrk','generator/labels.lsrk','generator/variety.lsrk'])+'\n'+production('styles')+'\n'

from pathlib import Path
for shared in Path('ledger/vendor/shared').glob('*.lsrk'):
    assert shared.read_bytes()==Path('shared',shared.name).read_bytes(),shared.name
