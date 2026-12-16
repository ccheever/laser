"""The release suites omit this debug-only measurement work law."""
import json
import os
from pathlib import Path
import re

from check import COMMANDS, OUT, run

name='scrollbar_measurement_observes_each_scroller_once_per_round'
env={'LC_LIB':str(OUT),'RUSTFLAGS':f'-Lnative={OUT}','CARGO_TARGET_DIR':str(OUT/'adapter-target')}
log=run('cargo','test','--offline','--locked','-p','exact-layout-corpus','--bin',
        'exact-layout-corpus',name,'--','--nocapture','--test-threads=1',
        cwd=OUT/'integrated',env=env)
(OUT/'measurement-work.log').write_bytes(log)
rows=re.findall(r'(?:Grid|Block|Flex) [0-9]+ scrollers, seed (?:true|false): [0-9]+ layouts, [0-9]+ posts, [0-9]+ lookups',
                log.decode(errors='replace'))
assert len(rows)==12 and b'1 passed; 0 failed' in log
result={'exact3_pin':os.environ['EXACT3_PIN'],'compiler_pin':os.environ['K_PIN'],
        'rustc':run('rustc','--version').decode().strip(),'commands':COMMANDS,
        'test':name,'passed':1,'work':rows}
print('\n'.join(rows))
path=Path('evidence.json')
evidence=json.loads(path.read_text())
assert evidence['compiler_pin']==result['compiler_pin'] and evidence['exact3_pin']==result['exact3_pin']
evidence['rung3']['debug_measurement']=result
import sys
sys.path.insert(0,str(Path('inline/oracle').resolve()))
from debug import verify
result['commands']=list(COMMANDS)
evidence['rung3']['debug_inline']=verify(env)
from consumption import verify as check_replies
evidence['rung3']['inline_replies']=check_replies(env)
path.write_text(json.dumps(evidence,indent=2)+'\n')
if evidence['rung3']['debug_inline']['adapter']['exit']:
    raise SystemExit(3)
