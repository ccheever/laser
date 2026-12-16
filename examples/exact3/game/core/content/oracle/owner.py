"""Use the lead's source projection for a native owner with executable providers."""
import os, re, sys
from pathlib import Path
group=Path(os.environ['GROUP'])
sys.path.insert(0,str(group.parent/'oracle'))
from shared import directory,internal
src=internal(directory/'arguments.lsrk')+internal(directory/'payload.lsrk')
data=group.parent/'vendor/game/data/current'
src+=''.join((data/file).read_text() for file in ['primitives.lsrk','sip.lsrk','text.lsrk','digest.lsrk'])
content=(group/'content.lsrk').read_text()
for name in ['gc_content_hash','GcContentWork','GcContentValue','gc_content_empty_work',
             'gc_content_make_blob','gc_content_seal_blob']:
    decl=re.search(r'^(?:pub )?(?:fn|record) '+name+r'\b.*\n(?:\t.*\n)*',content,re.M)
    assert decl,name
    src+=decl[0]
src=src.replace('@export_abi\n','').replace('pub fn ','fn ').replace('pub record ','record ')
print(src,end='')
