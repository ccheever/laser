"""Replay the same unmodified source budget assertion on each built test binary."""
import json
import os
from pathlib import Path
import re

import integration as i

case='ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result'
failed=False
for tag,log in [('reference','harvest'),('linked','library')]:
    output=(i.work/(log+'.log')).read_text()
    binary=re.search(r'Running unittests src/lib.rs \(([^)]+)\)',output).group(1)
    result=i.launch([binary,'--exact',case],'ratchet-'+tag)
    result['command']=result['command'].replace(binary,'$'+tag.upper()+'_TEST_BINARY')
    result['build_log']=log
    result['compiler_pin']=os.environ['K_PIN']
    result['rust_pin']=os.environ['EXACT3_PIN']
    Path('ratchet-'+tag+'.json').write_text(json.dumps(result,indent=2)+'\n')
    failed|=bool(result['exit'])
raise SystemExit(int(failed))
