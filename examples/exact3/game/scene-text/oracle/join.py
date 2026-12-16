"""Select whole declarations from unchanged dependencies in source order."""
from pathlib import Path
import re

def select(file,names):
    text=Path('vendor/game/'+file+'.lsrk').read_text()
    found=[]
    for m in re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:record|fn|const) (\w+).*(?:\n\t.*)*',text,re.M):
        if m[1] in names.split():
            found.append(m[0])
    assert len(found)==len(names.split()), file
    return '\n'.join(found)+'\n'

def providers():
    return (Path('vendor/base/fields.lsrk').read_text()+'\n'+
            Path('vendor/base/number.lsrk').read_text().split('\n',1)[1]+'\n'+
            select('data/types','GDSip')+
            select('data/text','gd_utf8')+
            Path('vendor/game/data/digest.lsrk').read_text()+'\n'+
            select('core/content/content','gc_content_hash')+
            select('core/content/authoring','GC_CONTENT_NONE gc_authoring_description_numeric_kind GcContentExtent gc_content_command_tool gc_content_extent_text gc_authoring_description_check_command_extents gc_authoring_description_digest')+
            select('core/content/look_rows','gc_look_part_digest'))

def joined():
    # The vendor declarations are selected into one ABI module. Resolve
    # local record imports in dependency order, checking each direct import.
    files=Path('modules').read_text().split()
    sources=[]
    for i,file in enumerate(files):
        text=Path(file).read_text()
        while text.startswith('from '):
            line,text=text.split('\n',1)
            match=re.fullmatch(r'from "([\w.]+)" import (.+)',line)
            assert match and match[1] in files[:i],line
            owner=Path(match[1]).read_text()
            for name in match[2].split(', '):
                assert re.search(r'(?m)^pub (?:record|fn) '+re.escape(name)+r'[:(]',owner),line
        sources.append(text)
    return providers()+'\n'.join(sources)
