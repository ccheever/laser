"""Standalone replay of the committed K vectors for kmutate."""
from pathlib import Path
import json, os, re, subprocess, tempfile


def canonical(s):
    return s.expandtabs(2).strip()+'\n'


def joined():
    sources = Path('oracle/order').read_text().splitlines()
    body = '\n'.join(canonical(re.sub(r'(?m)^from .*$', '', Path(p).read_text())) for p in sources)
    return body


if __name__=='__main__':
    vectors=Path('oracle/vectors.txt').read_text()
    private=Path('oracle/private.lsrk')
    if private.exists():
        vectors+=canonical(private.read_text())
    with tempfile.TemporaryDirectory() as tmp:
        path=Path(tmp)/'replay.lsrk'
        path.write_text(joined()+'\n'+vectors)
        result=subprocess.run([os.environ['LASER'],'test',path,'--json'],capture_output=True,text=True)
        if result.returncode:
            raise SystemExit(result.stderr[-500:]+result.stdout[-250:])
        v=json.loads(result.stdout)
        assert v['ok'] and v['passed']==vectors.count('pub fn test_')
        assert set(v['arms'])=={'native-o3','native-asan-ubsan','pilot'}
