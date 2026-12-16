"""One small ICU callback fixture, in either a kmutate copy or the full check."""
from pathlib import Path
import json, os, subprocess, sys
def source():
    code=Path('provider.lsrk').read_text()
    # Limit only the current row collection to one byte to force a short write.
    limited=code[code.index('owner JpProvider:'):].replace('JpProvider','JpLimited')
    limited=limited.replace('rows: Arena[u8]=arena_new(0)','rows: Arena[u8]=arena_new(1)')
    return '\n'.join([code,limited,Path('oracle/provider_cases.lsrk').read_text()])

if __name__=='__main__':
    root=Path(os.environ['KMUTATE_ROOT']) if 'KMUTATE_ROOT' in os.environ else Path.cwd()
    p=root/'provider_test.lsrk'
    p.write_text(source())
    if sys.argv[1:]==['fast']:
        r=subprocess.check_output([os.environ['LASER'],'run',p,'--entry','jp_quick'],text=True)
        assert r.strip()=='1',r
    else:
        r=json.loads(subprocess.check_output([os.environ['LASER'],'test',p,'--json']))
        assert r['ok'] and not r['entry_errors'] and r['passed'] and len(r['entries'])==1
        assert r['entries'][0]['status']=='complete'
