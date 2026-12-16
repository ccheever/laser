"""Rerun exactly the recorded survivors with an expanded comparison."""
import capacity
import csv, hashlib, json, os, shutil, subprocess, tempfile
from pathlib import Path
from quick import files, fingerprint
from stage import stage_process

def check(folder,work):
    assert (folder/'fingerprint').read_text().strip()==fingerprint()
    script=Path('oracle/wasm.js').read_text()+Path('oracle/regression.js').read_text()+Path('oracle/boundary.js').read_text()
    def exercise(path):
        return subprocess.run(['node','-',path],input=script,text=True,capture_output=True,timeout=90)
    original=exercise(work/'art.wasm')
    assert original.returncode==0,original.stderr[:400]
    with open('mutation-survivors.tsv') as f:
        equivalent={(r['file'],r['line'],r['was'],r['became']) for r in csv.DictReader(f,delimiter='\t')}
    slow=[]
    stalled=[]
    allowed=[]
    result=[]
    with tempfile.TemporaryDirectory() as tmp:
        d=Path(tmp)
        stage_process(d)
        capacity.check(d,Path('workspaces.lsrk').read_text(),False)
        for f in Path('vendor/base').glob('*.lsrk'):
            shutil.copy(f,d)
        def build(fault=None,change=None):
            source='\n'.join(change if f==fault else f.read_text() for f in files())
            (d/'artifacts.lsrk').write_text(source)
            subprocess.run([os.environ['LASER'],'build','artifacts.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=d,check=True,stdout=subprocess.DEVNULL)
            return exercise(d/'fault.wasm')
        baseline=build()
        assert baseline.returncode==0,baseline.stderr[:400]
        for path in sorted(folder.glob('*.tsv')):
            with path.open() as stream:
                rows=list(csv.DictReader(stream,delimiter='\t'))
            for row in rows:
                again=row['result']=='refused' and int(row['seconds'])>=15
                if not again and row['result']!='SURVIVED': continue
                if again and row['was'] in ('i<log.len','i<text.len','start<log.len') and row['became']=='false':
                    # Each fault disables the only increment past a delimiter.
                    # Keep these separate from observed assertion failures.
                    stalled.append([row['file'],int(row['line']),row['was']])
                    continue
                key=(row['file'],row['line'],row['was'],row['became'])
                if key in equivalent:
                    allowed.append(key)
                    continue
                fault=Path(row['file'])
                lines=fault.read_text().splitlines(keepends=True)
                i=int(row['line'])-1
                was=row['was']
                original=lines[i]
                assert original.strip()==row['source'] and was in original,row
                # kmutate records a line and spelling but no column.
                # Recheck every matching token when the line is ambiguous.
                import re
                pattern=(r'\b'+was+r'\b') if was.isalpha() else re.escape(was)
                if was in ('<','>'): pattern=r'(?<![<>])'+was+r'(?![=<>])'
                spans=list(re.finditer(pattern,original))
                assert spans,row
                for hit in spans:
                    lines[i]=original[:hit.start()]+row['became'].replace('(removed)','')+original[hit.end():]
                    if was=='path.len>0xffffffff-25':
                        capacity.check(d,''.join(lines),True)
                        continue
                    test=build(fault,''.join(lines))
                    assert test.returncode==1 and 'AssertionError' in test.stderr,(row,test.stderr[:500])
                (slow if again else result).append([str(fault),i+1,was,row['became'],len(spans)])
    assert sorted(allowed)==sorted(equivalent)
    return dict(slow_rechecked=slow,nonprogress=stalled,equivalent=allowed,script_sha256=hashlib.sha256(script.encode()).hexdigest(),refused=result)

if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR'])/'artifacts'
    print(json.dumps(check(work/'sweep2',work)))
