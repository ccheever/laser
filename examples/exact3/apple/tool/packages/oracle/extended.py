"""Additional host checks on the archive and overlay installed by check.sh."""
import hashlib
import json
import os
import re
import sys
from pathlib import Path
import integration as i

# Test cases in the shared tool have permission to signal their own
# children. This lane cannot run the one case which also signals PID 1.
suite = {
    'tool': ['--lib','--','--test-threads=1','--skip',
             'terminating_an_exited_process_is_done_and_a_refused_signal_is_not'],
    'device': ['--test','native_input_links','--','--ignored','--test-threads=1'],
}
source=re.sub(r"^from .*$","", "\n".join(Path(p).read_text() for p in
    Path("order").read_text().splitlines()),flags=re.M)
assert (i.work/'packages.lsrk').read_text()==source
assert (i.src/'packages.rs').read_bytes()==(i.work/'abi/packages.rs').read_bytes()
for case in sys.argv[1:]:
    report=i.launch(i.cargo+['exact-apple-tool',*suite[case]],case)
    report['source_sha256']=hashlib.sha256(source.encode()).hexdigest()
    report['compiler_pin']=os.environ['K_PIN']
    report['rust_pin']=os.environ['EXACT3_PIN']
    path=Path(case+'-evidence.json')
    path.write_text(json.dumps(report,indent=2).replace(str(i.work),'$WORK')+'\n')
    if report['exit']: raise SystemExit(1)
