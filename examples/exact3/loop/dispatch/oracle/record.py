from pathlib import Path
import check as c
import runtime,project
import sys,json
def stage():
    s=runtime.stage()+'\n'+project.source()
    imports={}
    body=[]
    for source in [s,Path('record.lsrk').read_text(),Path('selection.lsrk').read_text(),Path('allowance.lsrk').read_text()]:
        for line in source.splitlines():
            if line.startswith('from "'):
                file,symbols=line.split(' import ')
                imports.setdefault(file,{}).update(dict.fromkeys(symbols.split(', ')))
            else: body.append(line)
    return ''.join(file+' import '+', '.join(symbols)+'\n' for file,symbols in imports.items())+'\n'.join(body)+'\n'
def build():
    (c.work/'dispatch.lsrk').write_text(stage())
    return c.build()
if __name__=='__main__':
    c.work=c.work/'records'
    print(build())

def probes(name):
    (c.work/(name+'.js')).write_text(Path('oracle/wasm.js').read_text().split('function replay(')[0]+Path('oracle/'+name+'.js').read_text())
    c.run(['node',name+'.js','dispatch.wasm'])

def verify():
    old=c.work
    try:
        c.work=old/'records'
        builds=build()
        names=['record','selection','allowance']
        for name in names: probes(name)
        cases='\n'.join(Path('oracle/'+name+'.in').read_text() for name in names)
        (c.work/'checks.lsrk').write_text((c.work/'dispatch.lsrk').read_text()+'\n'+cases)
        r=json.loads(c.run([c.laser,'test','checks.lsrk','--json']))
        assert r['ok'] and r['entry_errors']==0 and len(r['arms'])==3 and r['passed']==cases.count('pub fn test_')
        assert [(Path(i['path']).name,i['status']) for i in r['entries']]==[('checks.lsrk','complete')]
        return dict(builds=builds,passed=r['passed'],arms=r['arms'],command='laser test checks.lsrk --json',wasm=['node '+k+'.js dispatch.wasm' for k in names])
    finally:
        c.work=old
