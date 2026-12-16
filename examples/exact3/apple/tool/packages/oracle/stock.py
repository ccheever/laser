"""Run a named AppKit control against an isolated copy of the unmodified workspace."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import integration as i

cases=['embedded_framework_drives_and_retires_a_pdf_view']
if sys.argv[1:]==['all']:
    cases.extend(['local_packages_deliver_', 'cold_protocol_link_reaches_the_routed_provider'])
elif sys.argv[1:]:
    raise SystemExit("usage: ./check.sh extended stock [all]")
base=i.work/'stock'
base.mkdir(exist_ok=True)
i.tree=base/'tree'
if not i.tree.exists():
    shutil.copytree(i.reference,i.tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    subprocess.run(['git','init','-q'],cwd=i.tree,check=True)
for name in ['apple/tool','host/macos']:
    for file in (i.reference/name).rglob('*.rs'):
        assert file.read_bytes()==(i.tree/file.relative_to(i.reference)).read_bytes()
os.environ['CARGO_TARGET_DIR']=str(base/'target')
result=i.launch(i.cargo+['exact-macos','--test','ibex','--','--ignored','--test-threads=1',*cases],'stock')
result['rust_pin']=os.environ['EXACT3_PIN']
result['test_sha256']=hashlib.sha256((i.tree/'host/macos/tests/ibex.rs').read_bytes()).hexdigest()
Path('stock-evidence.json').write_text(json.dumps(result,indent=2).replace(str(i.work),'$WORK')+'\n')
raise SystemExit(int(bool(result['exit'])))
