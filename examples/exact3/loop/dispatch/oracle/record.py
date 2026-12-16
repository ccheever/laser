from pathlib import Path
import check as c
import runtime,project
import sys,json
def stage():
    s=runtime.stage()+'\n'+project.source()
    name=Path('record.lsrk').read_text()
    return name.split('\n',1)[0]+'\n'+s+'\n'+name.split('\n',1)[1]
def build():
    (c.work/'dispatch.lsrk').write_text(stage())
    return c.build()
if __name__=='__main__':
    c.work=c.work/'records'
    print(build())

def probes():
    (c.work/'record.js').write_text(Path('oracle/wasm.js').read_text().split('function replay(')[0]+Path('oracle/record.js').read_text())
    c.run(['node','record.js','dispatch.wasm'])

def verify():
    old=c.work
    try:
        c.work=old/'records'
        builds=build()
        probes()
        (c.work/'checks.lsrk').write_text((c.work/'dispatch.lsrk').read_text()+'\n'+Path('oracle/record.in').read_text())
        r=json.loads(c.run([c.laser,'test','checks.lsrk','--json']))
        assert r['ok'] and r['entry_errors']==0 and len(r['arms'])==3 and r['passed']==Path('oracle/record.in').read_text().count('pub fn test_')
        assert [(Path(i['path']).name,i['status']) for i in r['entries']]==[('checks.lsrk','complete')]
        return dict(builds=builds,passed=r['passed'],arms=r['arms'],command='laser test checks.lsrk --json',wasm='node record.js dispatch.wasm')
    finally:
        c.work=old
