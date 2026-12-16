"""Load the canonical shared owners in the same order as the aggregate build."""
from pathlib import Path
from group import join, production

shared=[Path('shared',stem+'.lsrk') for stem in (
    'keys','frames','files','digests','readings','captures','summaries','nodes','visitors',
    'clusters','witnesses','session','declarations','html')]
imports=join(['vendor/base/'+m+'.lsrk' for m in ['fields','cursor','number','text','radix','pull']]+[
    'shared.lsrk','frames/ranges.lsrk','frames/geometry.lsrk','frames/box_page.lsrk',
    'captures/vendor/base/digest.lsrk','captures/paths.lsrk','captures/captures.lsrk',
    'generator/vendor/base/table.lsrk','generator/labels.lsrk','generator/variety.lsrk']+
    shared)+'\n'+production('styles')+'\n'
