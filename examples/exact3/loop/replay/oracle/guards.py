"""Recheck both occurrences of the escaped disjunction and fractional growth."""
import hashlib, json, re, subprocess, tempfile
from pathlib import Path
import changes, stage

def check(c,additional):
    escaped=[(['simulate.lsrk','13','or','and'],2),(['projection.lsrk','70','peak<1.0','false'],1)]
    script=Path('oracle/wasm.js').read_text().split('function compare(')[0]
    script+=Path('oracle/changes/common.js').read_text()+Path('oracle/changes/guard.js').read_text()
    def test(binary,refuse):
        p=subprocess.run(['node','-',binary],input=script,text=True,capture_output=True,timeout=60)
        if refuse:
            assert p.returncode==1 and ('AssertionError' in p.stderr or 'RuntimeError' in p.stderr),p.stderr
        else:
            assert p.returncode==0,p.stderr
    test(c.stage/'replay.wasm',False)
    paths=[*changes.base,*changes.shared,*sorted(Path('vendor/base').glob('*.lsrk')),
           'oracle/guards.py','oracle/changes/guard.js','oracle/changes/common.js',
           'oracle/wasm.js','oracle/changes.py','oracle/stage.py','oracle/initial.order','oracle/faults.py']
    expected=dict(compiler=c.run([c.laser,'--version']).strip(),
            inputs={str(p):hashlib.sha256(Path(p).read_bytes()).hexdigest() for p in paths},rejected=3)
    cache=Path('oracle/changes/guard.json')
    if not cache.exists() or json.loads(cache.read_text())!=expected:
        with tempfile.TemporaryDirectory() as d:
            folder=Path(d)
            for (name,number,before,after),count in escaped:
                lines=Path(name).read_text().splitlines()
                i=int(number)-1
                line=lines[i]
                ops=list(re.finditer(r'\b'+re.escape(before)+r'\b',line))
                assert len(ops)==count
                for op in ops:
                    lines[i]=line[:op.start()]+after+line[op.end():]
                    mutant=folder/name
                    mutant.write_text('\n'.join(lines)+'\n')
                    stage.assemble(folder,[mutant if s==name else s for s in changes.base])
                    import faults
                    faults.build(c.run,c.laser,folder)
                    test(folder/'replay.wasm',True)
        cache.write_text(json.dumps(expected,indent=2)+'\n')
    for row,_ in escaped:
        report=additional[row[0]]
        report['equivalent'].remove(row)
        report['refused_after_probe']=[row]
