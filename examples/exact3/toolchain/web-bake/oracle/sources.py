from pathlib import Path
import re
base=['vendor/base/006/'+f for f in ('fields','text','radix','number','pull','json')]
sections={'work':['lib'],'refusal':base+['vendor/plan/debug','bytes','refusal']}

def join(files):
    return '\n'.join(re.sub(r'^from .* import .*$', '',Path(f+'.lsrk').read_text(),flags=re.M) for f in files)
plan=['vendor/plan/'+f for f in ('types','entry','reader','writer','pool')]+['vendor/plan/values/'+f for f in ('slots','scalar','page','fields','shared','text','value','encode')]
sections['plan']=['vendor/base/006/text']+plan
sections['admit']=['lib','vendor/base/006/text','bytes','types','admission']
sections['vm']=sections['admit']+['decode']
sections['vm']+=['numeric','memory']
sections['vm']+=['vm']
sections['interp']=sections['vm']+['vendor/plan/debug']+plan+['interpreter']
sections['interp']+=['errors']
