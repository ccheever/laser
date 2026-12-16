import re
from pathlib import Path

def function(text,name):
    return re.search(r'^(?:pub )?fn '+name+r'\(.*\n(?:[ \t].*\n)+',text,re.M)[0]

def assemble_group(root):
    emit=root.parent/'emit'
    names=(emit/'names.lsrk').read_text()
    key=(emit/'texts.lsrk').read_text()
    reserved=(emit/'declarations.lsrk').read_text()
    param=(emit/'typescript.lsrk').read_text()
    scope=(root/'vendor/contract/syntax/names.lsrk').read_text()
    spelling=(root/'vendor/contract/syntax/spelling.lsrk').read_text()
    dependencies=[function(names,n) for n in ('cli_emit_word','cli_emit_digit','cli_emit_letter')]
    dependencies.extend([function(key,'cli_emit_key'),re.search('const CLI_EMIT_RESERVED: .*',reserved)[0],
                         function(param,'cli_emit_parameter'),re.search('const CS_SCOPE_STATUS: .*',scope)[0],
                         function(scope,'cs_scope_status'),function(spelling,'cs_one_spelling_edit')])
    src='\n'.join((root/f).read_text() for f in (root/'order').read_text().split())
    return src+'\n'+re.sub('^  +',lambda m:'\t'*(len(m[0])//2),'\n'.join(dependencies),flags=re.M)
