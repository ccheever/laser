"""Stage the syntax state API without bringing in the whole syntax parser."""
from pathlib import Path

def stage_syntax(directory):
    root=Path('vendor/syntax')
    def get(path):return (root/path).read_text()
    def helper(file,name):
        s=get('lex/'+file+'.lsrk')
        start=s.index('fn '+name+'(')
        return s[start:s.index('\n\n',start)]
    none=next(line for line in get('shared.lsrk').splitlines() if line.startswith('const CS_NONE:'))
    parts=['from "text.lsrk" import base_validate',none,
           helper('text','cs_invalid_utf8'),helper('grammar_table','cs_matches'),
           helper('grammar_table','cs_table_index'),helper('lib','cs_bytes'),get('tree/state.lsrk')]
    (directory/'fe_syntax.lsrk').write_text('\n\n'.join(parts))
