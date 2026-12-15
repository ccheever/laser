"""Small committed frames allow a mutation sweep without Cargo or the Rust tree."""
from pathlib import Path
import json, os, re
from fixtures import verify

def verify_frames():
    work=Path(os.environ['CARGO_TARGET_DIR'])/'fetch'
    data=(work/'packed.bin').read_bytes()
    pos=0
    compact=bytearray()
    for line in Path('oracle/vectors.jsonl').read_text().splitlines():
        start=pos
        for _ in range(5):
            pos+=4+int.from_bytes(data[pos:pos+4],'little')
        if json.loads(line)['three_arm']: compact.extend(data[start:pos])
    assert pos==len(data)
    verify('oracle/compact.gz',bytes(compact))
    for group in ('url','link','request','paged','failure'):
        file='messages' if group=='failure' else 'three'
        names={'failure':'(?:failure|diagnostic)','paged':'cursor'}.get(group,group)
        cases=re.findall(r'(?m)^@export_abi\npub fn test_fetch_'+names+r'_\d+\(\) -> bool:\n(?:\t[^\n]*\n)+',(work/(file+'.lsrk')).read_text())
        assert cases
        if group=='request':
            verify('oracle/km/request_more.lsrk','\n'.join(cases[18:]))
            cases=cases[:18]
        verify('oracle/km/'+group+'.lsrk','\n'.join(cases))

if __name__=='__main__': verify_frames()
