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
    syntax=repo.parent/'modules/vendor/syntax'
    for f in ('shared','lex/lib','lex/type_display','lex/debug_ranges'):
        text=(syntax/(f+'.lsrk')).read_text()
        chunks=re.split('(?m)(?=^(?:pub )?(?:const|fn|record|sum) )',text)
        for decl in chunks:
            if m:=re.match(r'(?:pub )?(?:fn|const) (CS_\w+|cs_\w+)',decl):
                deps[m[1]]=re.sub(r'(?m)^(?:  )+',lambda m:'\t'*(len(m[0])//2),decl.replace('@export_abi\n',''))
    names=set(re.findall(r'\b\w+',code))
    pending=list(names)
    while pending:
        extra=set(re.findall(r'\b\w+',deps.get(pending.pop(),'')))-names
        pending.extend(extra)
        names.update(extra)
    return '\n'.join(headers+[s for k,s in deps.items() if k in names]+[code])

reader_files=['declaration','implementation','package_views','schema','reader']

def reader(repo,parts=reader_files):
    deps=join(repo,['store']+parts)
    types=(repo/'json_types.lsrk').read_text().split('\n',1)[1].replace('@export_abi\n','')
    return deps.replace('import base_compare','import base_compare, base_scalar, base_whitespace, base_validate, base_encode_scalar').replace('import base_unquote','import base_unquote, base_quote\nfrom "number.lsrk" import base_digits, base_display\n'+types)

typed_files=['values','signature','schema_steps','typed']
def typed(repo):
    parts=['declaration','shapes','permissions','implementation','package_views','schema']+typed_files
    return 'from "frames.lsrk" import CliValueFrame, CliBare\n'+reader(repo,parts)
