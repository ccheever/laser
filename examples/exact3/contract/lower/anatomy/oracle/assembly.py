from pathlib import Path
import sys
src=Path(__file__).resolve().parent.parent
root=src.parent
sys.path.insert(0,str(root/'oracle'))
import join
from shared import stage_component_names, declarations, stage_host_rows, service_source
sys.path.pop(0)

def dependencies(roles=False):
    prefix=join.library(syntax=True,extra=['number','pull','json'])
    for f in ['tables','lookup','valued']:
        prefix+='\n'+join.joined(root/'tags'/(f+'.lsrk'))
    prefix+='\n'+join.joined(root/'params/text.lsrk')
    # The resolver only needs the suffix cursor from params.lsrk.
    # Keep its exact definition and avoid importing the numeric vendor
    # a second time in the group's isolated assembly.
    params=join.joined(root/'params/params.lsrk')
    start=params.index('fn cl_params_after(')
    prefix+='\n'+params[start:params.index('\n\n',start)]
    prefix+='\n'+join.joined(root/'params/resolve.lsrk')
    scale=join.joined(root/'params/scale.lsrk')
    start=scale.index('fn cl_params_scale_row(')
    prefix+='\n'+scale[start:scale.index('\n\n',start)]
    if roles:
        schema=root/'vendor/kernel/style/vendor/kernel/schema'
        for f in ('types','rom','common','build/rows'):
            prefix+='\n'+join.joined(schema/(f+'.lsrk')).expandtabs(2)
        for f in ('vendor/kernel/style/words','design/theme','design/roles'):
            fragment=join.joined(root/(f+'.lsrk')).expandtabs(2)
            # Only use theme helpers through the scoped leaf walk. The
            # later design owner and lint exports require a full Forma job.
            if f=='design/theme':
                fragment=fragment[:fragment.index('\n// Origin dispatch')]
            prefix+='\n'+fragment
    return prefix+'\n'

def stage(work,body,roles=True):
    (work/'types.lsrk').write_bytes((root/'types.lsrk').read_bytes())
    import re
    modules=re.findall(r'^from "([^"]+)" import .*',body,re.M)
    if roles and 'occurrences.lsrk' not in modules:
        body='from "occurrences.lsrk" import ClOccurrence, cl_occ_add\n'+body
        modules.append('occurrences.lsrk')
    for name in set(modules):
        (work/name).write_bytes((root/'shared'/name).read_bytes())
    if 'component_names.lsrk' in modules:
        (work/'text.lsrk').write_bytes((root/'vendor/base/text.lsrk').read_bytes())
        stage_component_names(root, work)
    if 'expansion.lsrk' in modules:
        (work/'table.lsrk').write_bytes((root/'vendor/base/table.lsrk').read_bytes())
    imports=re.findall(r'^from .+',body,re.M)
    body=re.sub(r'^from .+','',body,flags=re.M)
    prefix=dependencies(roles)
    if 'host_rows.lsrk' in modules:
        stage_hosts(work)
        prefix+='\n'+join.joined(root/'graphics/tags.lsrk')+'\n'
    if 'component_names.lsrk' in modules:
        # Import the same declarations that the lead stages transitively.
        # Keeping the flat exports too would produce two ABI symbols.
        text=join.joined(root/'vendor/base/text.lsrk').expandtabs(2)
        assert prefix.count(text)==1
        # Foundation's no_alloc proofs need the text bodies in scope.
        prefix=prefix.replace(text,text.replace('@export_abi\npub fn ','fn '))
        for name in ('BaseCursor','base_append','base_reserve','cl_check_anatomy'):
            fragment=declarations(prefix+body)[1].get(name)
            if fragment:
                if name=='cl_check_anatomy':
                    body=body.replace(fragment,'')
                else:
                    prefix=prefix.replace(fragment,'')
                if name in ('BaseCursor','base_append'): imports.append(f'from "component_name_ops.lsrk" import {name}')
        # Test builds give the private flat helpers link-visible names.
        # Qualify them only in this standalone join.
        local=set(re.findall(r'^.*?fn (base_\w+)\(',text,re.M))
        local.update(('cl_text','cl_put','base_claim','cl_anatomy_contains'))
        symbols=re.compile(r'\b('+'|'.join(sorted(local))+r')\b')
        prefix=symbols.sub(r'cl_anatomy_local_\1',prefix)
        body=symbols.sub(r'cl_anatomy_local_\1',body)
    return '\n'.join(imports)+'\n'+join.import_records(prefix+body)

def stage_hosts(work):
    import re
    sys.path.insert(0,str(root/'oracle'))
    try:
        stage_host_rows(work,service_source())
    finally:
        sys.path.pop(0)
    # The isolated component-name and host closures both pull in base.
    # Give the host closure's private dependencies distinct link names.
    path=work/'host_ops.lsrk'
    path.write_text(re.sub(r'\b(BaseCursor|base_\w+)\b',r'cl_anatomy_host_\1',path.read_text()))
