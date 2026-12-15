"""Preserve diagnostics and failure output without repeated Cargo warnings."""
from pathlib import Path
import re

def compact(name):
    p=Path('oracle/failures',name+'.txt')
    parts=re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',p.read_text())
    output=[]
    for part in parts:
        before,sep,after=part.partition('\nfailures:\n')
        if sep:
            before='\n'.join(line for line in before.splitlines() if
                         line.startswith(('     Running ','running ','test ','error'))) + '\n'
        output.append(before+sep+after)
    p.write_text('\n'.join(line.rstrip() for line in ''.join(output).rstrip().splitlines())+'\n')
