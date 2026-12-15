"""Corrupt one hash decision or publication at a time."""
import subprocess
from pathlib import Path
import os
import sys

edits = {
    'sealed': ('if content and not rehash:', 'if content:'),
    'missing': ('if not known: return GcResourcePlan', 'if known: return GcResourcePlan'),
    'sealed_memo': ('action: 1, digest: memo', 'action: 1, digest: 0'),
    'priority': ('if content and not rehash:', 'if content and not cached and not rehash:'),
    'memo': ('action: 2, digest: memo', 'action: 2, digest: 0'),
    'unknown': ('if known and cached and not rehash:', 'if cached and not rehash:'),
    'reuse': ('if known and cached and not rehash:', 'if known and not rehash:'),
    'force': ('if known and cached and not rehash:', 'if known and cached:'),
    'paged': ('if paged: return GcResourcePlan', 'if not paged: return GcResourcePlan'),
    'charge': ('digest:, charged: bytes', 'digest:, charged: 0'),
    'page_cache': ('publish: source==3', 'publish: source==2'),
    'encoded_cache': ('publish: true, digest:, charged: bytes', 'publish: false, digest:, charged: bytes'),
    'wrong_length': ('source<=3 and bytes==0', 'source<=3'),
    'zero': ('source>=1 and source<=3', 'source>=0 and source<=3'),
    'bad_action': ('source<=3 and bytes==0', 'source<=5 and bytes==0'),
    'return': ('publish: source==3, digest:,', 'publish: source==3, digest: 0,'),
}
failed=[]
text=Path('hash_test.lsrk').read_text()
for name, (old,new) in edits.items():
    assert text.count(old)==1,(name,old)
    path=Path(f'fault_{name}.lsrk')
    path.write_text(text.replace(old,new))
    result = subprocess.run([os.environ['LASER'],'test',str(path),'--target=native64'],
        stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    path.with_suffix('.log').write_text(result.stdout)
    if result.returncode==0 or 'FAIL test_gc_' not in result.stdout:
        failed.append(name)
        print('Surviving or invalid mutation', name, result.stdout[:260], flush=True)
    else:
        print('rejected', name, flush=True)
if failed: sys.exit(str(failed))
