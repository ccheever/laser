"""Seed faults in the smallest closed unit containing the real replay."""
from pathlib import Path
import json
from stage import stage_k

def seed(work,stage,run,laser,tests):
    faults=[
        ('expr_calls','if f>62:', 'if f>63:', ['unknown']),
        ('expr_calls','extent(f): return 3','extent(f): return 2',['map']),
        ('expr_calls','return web_call_check(f)!=0','return false',['map']),
        ('expr_helpers','selected&6144','selected&0',['defs']),
        ('expr_helpers','return web_lower_concat_js(a:, b:, checked: true','return web_lower_concat_js(a:, b:, checked: false',['checked_concat']),
        ('expr_helpers','if helper==14:','if helper==99:',['source']),
        ('expr_analysis','if read or end!=0','if read and end!=0',['reuse']),
        ('expr_alternatives','if leaves==WEB_LOWER_LIMIT','if leaves==63',['lift']),
        ('expr_alternatives','count=65','count=64',['evidence']),
        ('witness_review','if header!=0:', 'if header==0:', ['review_']),
        ('witness_map','if digest:', 'if not digest:', ['artifact_']),
        ('witness','if pos>=56','if pos>56',['digest']),
        ('witness','return as_i64(pos)','return as_i64(pos)+1',['bytes']),
        ('expr_finite','if op==6 or','if op==61 or',['facts']),
        ('lower_fold','if f==23:', 'if false:', ['fold']),
        ('alternative_fields','if accept(part):','if not accept(part):', ['field_']),
        ('finite_keys','if cmp==0:', 'if false:', ['intern_']),
        ('lower_walk','return op==47','return false',['walk_']),
        ('lower_reasons','slots[id*2+1]==0','slots[id*2+1]!=0',['reasons']),
        ('lowering','if op==9 and roots.len!=0:', 'if false:', ['parameter']),
        ('lowering','if frame.stack==0: return -6','if frame.stack==0: return -7',['body']),
        ('lowering','or op==19 or (op==33','or op==17 or (op==33',['body']),
        ('lower_print','b"e.target.value"','b"e.value"',['body']),
        ('witness_build','if i<derives:', 'if i<=derives:', ['witness_records']),
        ('lower_stage','b"}else{"', 'b"}{"', ['stage_branch']),
        ('finite_visit','if dimension and direction==0:', 'if false:', ['visit_']),
        ('finite_visit','s: b"?"','s: b":"',['visit_fixture']),
        ('web_decode','raw=as_u64(lengths[as_u32(arg)])', 'raw=arg', ['decode_bytes']),
        ('alternative_values','b"==="', 'b"=="', ['alt_']),
        ('witness_check','if code==3:', 'if false:', ['verify_']),
        ('witness_publish','fold: true','fold: false',['publish_']),
        ('witness_plan','let action=i>=derives', 'let action=i>derives', ['plan_records']),
    ]
    from mutate import groups
    stage['refused']=[]
    prefix='pub fn test_web_lower_'
    for name,good,bad,labels in faults:
        folder=work/'seeded'
        folder.mkdir(exist_ok=True)
        paths=groups(name)
        p=stage_k(folder,paths)
        src=p.read_text()
        body=Path(name+'.lsrk').read_text().expandtabs(2)
        impl='\n'.join(line for line in body.splitlines() if not line.startswith('from '))
        assert good in impl and impl in src,good
        mutated=src.replace(impl,impl.replace(good,bad,1),1)
        selected=[prefix+x for x in tests.split(prefix)[1:] if any(x.startswith(label) for label in labels)]
        assert selected
        if 'body' in labels:
            selected.insert(0,Path('oracle/body_test.lsrk').read_text())
        p.write_text(mutated+'\n'+'\n'.join(selected).expandtabs(2))
        result=json.loads(run(laser,'test',p,'--json',reject=True))
        assert not result['ok'] and result['failed']>0
        entry,=result['entries']
        assert entry['path']==str(p) and entry['status']=='complete' and result['entry_errors']==0
        assert result['failed']==sum(t['status']=='failed' for t in entry['tests'])
        stage['refused'].append(dict(file=name,original=good,fault=bad,failed=result['failed']))
        print(name,good,result['failed'],flush=True)
