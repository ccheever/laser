"""Reissue later compile inputs after the corresponding stock assertions abort."""
import re

def extra(src,group):
    if group=='it/timelines':
        name='probe_grammar'
        start=src.index('for (attr, says) in [')
        stop=src.index('.unwrap_err();',start)
        body=src[start:stop].replace('(attr, says)','(attr, _says)').replace('let error =','let _ =')+';\n}'
    elif group=='it/keyframes':
        name='probe_keys'
        body=''
        for ident in ['list','computed','unknown']:
            declarations=re.findall('^    let '+ident+' = ".+";$',src,re.M)
            assert len(declarations)==1
            body+=declarations[0]+'\nlet _=crate::entry::compile('+ident+');\n'
    elif group=='it/motion_feel':
        name='probe_viewport_type'
        [line]=re.findall('^    let wrong = ".+";$',src,re.M)
        body=line+'\nlet _=crate::entry::bake(crate::entry::compile(wrong).unwrap(), NoData);'
    else:
        return [],src
    return [name],src+'\nfn '+name+'(){\n'+body+'\n}\n'
