"""Standalone projection of the joined bytecode provider."""
from pathlib import Path
import re, shutil

def source(work):
    files=Path('join.txt').read_text().splitlines()
    shutil.copy('../types.lsrk',work)
    pre='from "types.lsrk" import CpInstruction\nfrom "types.lsrk" import CpLiteral\n'
    def pick(file,names):
        s=Path('../bytecode/vendor/core-eval/'+file+'.lsrk').read_text()
        result=''
        for name in names.split():
            fragment,=re.findall(r'^(?:pub )?(?:fn|const) '+name+r'\b[^\n]*(?:\n\t[^\n]*)*',s,re.M)
            result+=fragment+'\n'
        return result
    pre+=pick('strings','CE_BAD CE_SPACE')+pick('wire','CE_WIDTH ce_instruction')
    pre+=Path('../bytecode/scan.lsrk').read_text().replace('@export_abi\n','')
    return pre+'\n'+'\n'.join(Path(file).read_text() for file in files)
