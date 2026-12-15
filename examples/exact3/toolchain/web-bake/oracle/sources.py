from pathlib import Path
import re
base=['vendor/base/006/'+f for f in ('fields','text','radix','number','pull','json')]
sections={'work':['lib'],'refusal':base+['vendor/plan/debug','bytes','refusal']}

def join(files,root=Path(".")):
    return '\n'.join(re.sub(r'^from .* import .*$', '',re.sub('^ +',lambda m:'\t'*(len(m[0])//2),(root/(f+'.lsrk')).read_text(),flags=re.M),flags=re.M) for f in files)
plan=['vendor/plan/'+f for f in ('types','entry','reader','writer','pool')]+['vendor/plan/values/'+f for f in ('slots','scalar','page','fields','shared','text','value','encode')]
sections['plan']=['vendor/base/006/text']+plan
sections['admit']=['lib','vendor/base/006/text','bytes','types','admission']
sections['vm']=sections['admit']+['decode']
sections['vm']+=['numeric','memory']
sections['vm']+=['vm']
sections['interp']=sections['vm']+['vendor/plan/debug']+plan+['interpreter']
sections['interp']+=['errors']
sections['cli']=base+['vendor/base/006/digest','vendor/base/006/codec','vendor/plan/debug','bytes','refusal','lib','types','admission','errors','metadata']
sections['cli']+=['rust']
sections['cli']+=['selection']
sections['guest']=['vendor/base/006/text','wasm_abi']
sections['cli']+=['manifest','wasm_abi']
sections['cli']+=['json_error','main']
sections['guest']+=['wire']
sections['cli']+=['wire']
