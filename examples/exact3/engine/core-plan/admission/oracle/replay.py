import json, os, subprocess, tempfile
from pathlib import Path

def source():
    return '\n'.join(Path(f).read_text() for f in Path('join.txt').read_text().splitlines())

def tests():
    rows=Path('oracle/direct.vec').read_text().splitlines()
    return ''.join('@export_abi\npub fn test_cp_admission_direct_%d() -> u32:\n  if %s: return 0\n  return 1\n' % (i,test) for i,test in enumerate(rows))

def verify(data):
    assert data['ok'] and data['passed'] and data['failed']==0 and not data['entry_errors']
    assert [(e['path'],e['status']) for e in data['entries']]==[('suite.lsrk','complete')]
    assert data['passed']==tests().count('pub fn test_cp_')

if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        Path(tmp,'suite.lsrk').write_text(source()+tests())
        run=subprocess.run([os.environ['LASER'],'test','suite.lsrk','--json'],cwd=tmp,
                           env=dict(os.environ,LASER_CACHE_DIR=tmp+'/cache'),capture_output=True,check=True)
        verify(json.loads(run.stdout))
