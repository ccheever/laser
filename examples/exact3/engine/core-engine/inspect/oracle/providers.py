"""Select the same wire decoder and shared rows as the engine join."""
from pathlib import Path as P
import re,os

def providers():
    root=P(os.environ.get("CE_TYPES","../types.lsrk")).resolve().parent
    views=(root/'shared/views.lsrk').read_text()
    views=re.sub('^pub fn (?=.*Arena\\[)', 'fn ',views,flags=re.M)
    blocks=[re.sub('^from .*$', '', views,flags=re.M)]
    for file,names in [('strings',['CE_BAD','CE_SPACE']),('wire',['CE_WIDTH','ce_instruction'])]:
        source=(root/'vendor/engine/core-eval'/(file+'.lsrk')).read_text()
        items=re.split(r'(?=^(?:pub )?(?:fn|const|record) )',source,flags=re.M)
        for name in names:
            block,=[b for b in items if re.match(r'(?:pub )?(?:fn|const) '+name+r'\b',b)]
            blocks.append(block)
    return '\n'.join(blocks)+'\n'
