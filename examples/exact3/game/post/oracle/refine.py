"""Run only the supplemental vectors on the faults surviving the fixed sweep."""
import hashlib,json,os,subprocess,sys,tempfile
from pathlib import Path

def digest(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def read(p):
    return json.loads(Path(p).read_text())
def check_inputs(data):
    assert data['inputs']['laser']==compiler
    for p,h in data['inputs']['sha256'].items():
        assert digest(p)==h,p

def stage(name, row=None):
    # Same checked K under all three arms. Never accept a parse failure,
    # timeout, or broken harness as a differential rejection.
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        root=Path(tmp)
        if name=='owner':
            subprocess.run(['bash','oracle/store.sh','prepare'],check=True,env=dict(os.environ,W=tmp))
            src=(root/'store.lsrk').read_text()
        else:
            src=Path('vendor/game/render-core/keys/snippet.lsrk').read_text()
            src=src[src.index('pub fn rc_snippet_blend'):]+Path('blend.lsrk').read_text()
        if row:
            before=row['source']
            original=Path(row['file']).read_text().splitlines()
            i=int(row['line'])-1
            assert original[i].strip()==before and before.count(row['was'])==1,before
            context='\n'.join(original[i-2:i+2])
            assert src.count(context)==1,context
            src=src.replace(context,context.replace(before,before.replace(row['was'],row['became'])))
        program=root/'edges.lsrk'
        program.write_text(src+'\n'+Path('oracle/'+name+'_edge.lsrk').read_text())
        proc=subprocess.run([os.environ['LASER'],'test',str(program),'--json'],stdout=subprocess.PIPE,text=True,timeout=3600)
        output=json.loads(proc.stdout)
        assert len(output['entries'])==1 and output['entries'][0]['status']=='complete'
        if not row:
            assert proc.returncode==0 and output['ok'] and output['passed']
            return output['passed']
        assert proc.returncode!=0 and output['failed'] and not output['ok'],row
        return [v['test'] for v in output['failures']]

compiler=subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip()
baseline=read('oracle/mutation-sample.json')
current={}
history=[]
names=Path('modules').read_text().split()+['stage.lsrk','owner.lsrk','types.lsrk']
report=Path('oracle/supplement.json')
details={}
for f in names:
    path=Path('oracle/sweep-'+f+'.json')
    if not path.exists():
        for p in [f,'oracle/vectors','oracle/replay.py','oracle/private.lsrk']:
            assert baseline['inputs']['sha256'][p]==digest(p),p
        history.append(f)
        continue
    data=read(path)
    check_inputs(data)
    rows=data['runs']
    assert all(r['result'] in ('refused','SURVIVED') for r in rows)
    survivors=[r for r in rows if r['result']=='SURVIVED']
    if survivors:
        name=f.split('.')[0]
        inputs=[path,'oracle/refine.py','oracle/'+name+'_edge.lsrk']
        hashes={str(p):digest(p) for p in inputs}
        if sys.argv[1:]==['save']:
            details[f]=dict(sha256=hashes,passed=stage(name),recheck={})
        else:
            details[f]=read(report)[f]
            assert details[f]['sha256']==hashes
        for r in survivors:
            key=r['line']+': '+r['was']+' -> '+r['became']
            if name=='owner' and key=='103: v.view!=view or v.ordinal!=ordinal -> false':
                assert 'if v.view==view and v.ordinal==ordinal and v.entry==entry: return i' in Path(f).read_text()
                details[f]['equivalent']='The following return checks both keys again. Scanning later rows cannot introduce a match.'
                continue
            results=details[f]['recheck']
            if sys.argv[1:]==['save']:
                results[key]=stage(name,r)
            assert results[key],key
    extra=details.get(f,{})
    current[f]=dict(seeded=len(rows),first_refused=len(rows)-len(survivors),
                    supplemental_refused=len(extra.get('recheck',{})),equivalent=int('equivalent' in extra))
    assert len(survivors)==current[f]['supplemental_refused']+current[f]['equivalent']
if sys.argv[1:]==['save']:
    report.write_text(json.dumps(details,indent=2)+'\n')
print(json.dumps(dict(current=current,historical_only=dict(
    record='oracle/mutation-sample.json',laser=baseline['inputs']['laser'],
    files=history,refused=sum(len(baseline['runs'][f]) for f in history)))))
