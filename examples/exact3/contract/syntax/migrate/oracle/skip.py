"""Seed one bypass per entry in a disposable binding and relink the live caller."""
import os,subprocess,sys
from pathlib import Path
source=Path('abi/migration.rs').read_text()
ops={'cs_is_retired':'false','cs_is_slate_legacy':'false','cs_apply_edits':'0',
     'cs_retired_edits':'0','cs_migrate':'12','cs_mg_press':'0'}
for op,value in ops.items():
    i=source.index('{',source.index('pub fn '+op+'('))+1
    source=source[:i]+f'\n    if std::env::var("MG_SKIP").as_deref()==Ok("{op}") {{ return Ok({value}); }}'+source[i:]
Path('bypass.rs').write_text(source)
if sys.argv[1]=='test':
    subprocess.run(['./bypass','verify'],check=True)
    caught=[]
    for op in ops:
        result=subprocess.run(['./bypass','verify'],env=dict(os.environ,MG_SKIP=op),capture_output=True)
        if not result.returncode: raise AssertionError('surviving bypass '+op)
        caught.append(op)
    Path('skipped').write_text('\n'.join(caught)+'\n')
    print('Refused bypasses',*caught)
