from pathlib import Path
import re
base=['vendor/base/006/'+f for f in ('fields','text','radix','number','pull','json')]
sections={'work':['lib'],'refusal':base+['vendor/plan/debug','refusal']}

def join(files):
    return '\n'.join(re.sub(r'^from .* import .*$', '',Path(f+'.lsrk').read_text(),flags=re.M) for f in files)
