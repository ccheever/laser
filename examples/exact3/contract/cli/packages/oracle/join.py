"""Select the module group's existing store helpers for the scratch join."""
from pathlib import Path
import re

def join(repo,files):
    headers=['from "text.lsrk" import base_compare','from "pull.lsrk" import base_pull',
             'from "json.lsrk" import base_unquote']
    code='\n'.join((repo/(f+'.lsrk')).read_text() for f in files)
    deps={}
    for module in ('store','lists','texts','json'):
        for decl in re.split('(?m)(?=^(?:const|fn) )',(repo.parent/'modules'/(module+'.lsrk')).read_text()):
            if decl.startswith(('fn ','const ')):
                deps[decl.split()[1].split('(')[0].split(':')[0]]=decl
    names=set(re.findall(r'\b\w+',code))
    pending=list(names)
    while pending:
        extra=set(re.findall(r'\b\w+',deps.get(pending.pop(),'')))-names
        pending.extend(extra)
        names.update(extra)
    return '\n'.join(headers+[s for k,s in deps.items() if k in names]+[code])

reader_files=['declaration','implementation','package_views','schema','reader']

def reader(repo):
    deps=join(repo,['store']+reader_files)
    types=(repo/'json_types.lsrk').read_text().split('\n',1)[1].replace('@export_abi\n','')
    return deps.replace('import base_compare','import base_compare, base_scalar, base_whitespace, base_validate').replace('import base_unquote','import base_unquote, base_quote\nfrom "number.lsrk" import base_digits, base_display\n'+types)
