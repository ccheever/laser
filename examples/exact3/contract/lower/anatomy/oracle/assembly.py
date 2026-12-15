from pathlib import Path
import sys
src=Path(__file__).resolve().parent.parent
root=src.parent
sys.path.insert(0,str(root/'oracle'))
import join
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
            prefix+='\n'+join.joined(root/(f+'.lsrk')).expandtabs(2)
    return prefix+'\n'

def stage(work,body,roles=True):
    (work/'types.lsrk').write_bytes((root/'types.lsrk').read_bytes())
    return join.import_records(dependencies(roles)+body)
