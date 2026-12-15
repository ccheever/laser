"""Check every repeated fixture invocation in its original order."""
import hashlib,json,os,subprocess
from pathlib import Path
from replay import cases

def literal(data):
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in data)+'"'

def replay(work):
    data=Path('oracle/repeated.jsonl').read_bytes()
    assert data==(work/'repeated-inputs.jsonl').read_bytes()
    rows=[json.loads(line) for line in data.splitlines()]
    src=work/'fixture.lsrk'
    body=(work/'viewport.lsrk').read_text()
    src.write_text(body+'\n'+cases(rows,literal))
    laser=[os.environ['LASER'],'test',str(src),'--pilot-fuel','200000000','--json']
    result=json.loads(subprocess.check_output(laser))
    assert result['ok'] and result['passed']==len(rows) and len(rows)==6
    assert result['arms']==['native-o3','native-asan-ubsan','pilot']
    wasm=['node','oracle/wasm.mjs',str(work/'viewport.wasm'),'0','fixture']
    portable=json.loads(subprocess.check_output(wasm))
    assert portable['calls']==len(rows)
    def command(args):
        return ' '.join(args).replace(str(work),'$TMPDIR').replace(os.environ['LASER'],'$LASER')
    report=dict(sha256=hashlib.sha256(body.encode()).hexdigest(),
        trace=hashlib.sha256(data).hexdigest(),ops=[r[0] for r in rows],
        command='cargo run --locked --offline -p exact-static-web --example vp_repeated',
        comparison=json.loads((work/'repeated-inputs.log').read_text().splitlines()[-1]),
        replay=[command(laser),command(wasm)],arms=result['arms'],passed=result['passed'],wasm=portable)
    Path('oracle/repeated-check.json').write_text(json.dumps(report,indent=2)+'\n')
    return report

if __name__=='__main__':
    result=replay(Path(os.environ['TMPDIR']))
    path=Path('evidence.json')
    data=json.loads(path.read_text())
    assert result['sha256']==data['rung1']['sha256']
    assert result['comparison']['bytes']==data['rung3']['repeated']['bytes']
    assert result['comparison']['frames']==data['rung3']['repeated']['frames']
    data['rung2']['fixture']=result
    path.write_text(json.dumps(data,indent=2)+'\n')
    print(result)
