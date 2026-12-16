"""Replay surviving kmutate edits with independent copies of the affected call chain."""
import csv
import json
from pathlib import Path
import re
import subprocess

def definitions(text):
    return {m[1]:m[0] for m in re.finditer(r'^(?:pub )?fn (\w+)\([^\n]*\n(?:[ \t][^\n]*\n)+',text,re.M)}

def cases(code):
    funcs=definitions(code)
    tests=definitions(''.join(Path(f'oracle/{p}.txt').read_text() for p in ['engine','vectors','private']))
    with open('oracle/mutation-results.tsv') as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    for row in rows:
        if row['result']!='SURVIVED': continue
        stem=Path(row['file']).stem
        line=int(row['line'])
        if stem=='meta' and line in (12,128,132): continue
        # The nominal import shifted this repeated return by one line.
        if stem=="suite" and line==104: row["line"]=str(line+1)
        target={
            'bytes':'wire_error_5' if line in (83,88) else 'wire_error_4',
            'ibex3':'engine_message','cli':'wire_commands','suite':'sample_boundaries',
            'vm_api':'limits_short_seed','run':'verdict_edges' if line==22 else 'mask_combinations',
            'totals':'report_loans' if line<100 else 'report_counters'
        }[stem]
        yield row,tests['test_'+target]
    # Explicit faults for the successful path and data-dependent branches.
    for file,source,was,became,target in [
        ('meta','if end==limit: return limit','end==limit','false','meta_loan_bounds'),
        ('meta','if rows[0]==4:','==','!=','meta_4'),
        ('ibex3','if step==0: return 1','return 1','return 2','engine_actions'),
        ('lib','if not global: return ends.len','not global','global','realm_global_1'),
        ('lib','if step==1 and images: return 2','return 2','return 3','realm_requests'),
        ('main','return 256+t262_command','256','0','wire_entry'),
        ('run','if end==2: return as_u64(3)<<32','as_u64(3)','as_u64(4)','judge_66'),
        ('totals','if tag==5: n=t262_put','tag==5','tag==8','report_reason_5'),
        ('vm_api','words[1]=20000000','20000000','20000001','limits_true'),
        ('vm_api','if request==5: return JV_STR','JV_STR','JV_NULL','limits_shapes'),
        ('vm_api','return plan_value_is_str(v)','return plan','return not plan','limits_shapes'),
        ('meta','rows[i+1]=p','rows[i+1]=p','rows[i+1]=p+1','meta_publish'),
        ('cli','cursor[0]=i+1','i+1','i','wire_claim'),
        ('cli','if cores==0: return 1','return 1','return 2','wire_options'),
        ('totals','if row[i]>0xffffffffffffffff-totals[i]', '>', '>=', 'report_merge'),
        ('ibex3','if kind==4: return as_u64(prelude)','kind==4','kind==3','engine_base'),
        ('suite','if s[a-1]==32 and s.eq_at(a,name)', '==32', '==31', 'sample_spans'),
        ('run','if async_run: n=t262_put','if async_run','if not async_run','mask_program_loans'),
    ]:
        matches=[(i+1,l.strip()) for i,l in enumerate(Path(file+'.lsrk').read_text().splitlines()) if l.strip().startswith(source)]
        assert len(matches)==1,source
        line,source=matches[0]
        yield dict(file=file+'.lsrk',line=line,source=source,was=was,became=became),tests['test_'+target]

def variant(funcs,row,test,index):
    lines=Path(row['file']).read_text().splitlines()
    pos=int(row['line'])-1
    if lines[pos].strip()!=row['source']:
        matches=[i for i,line in enumerate(lines) if line.strip()==row['source']]
        assert len(matches)==1,row
        pos=matches[0]
    assert lines[pos].strip()==row['source'],row
    decl=next(i for i in range(pos,-1,-1) if re.match(r'^(pub )?fn ',lines[i]))
    name=re.search(r'fn (\w+)',lines[decl])[1]
    body=funcs[name].splitlines()
    at=pos-decl
    old,new=row['was'],row['became'].replace('(removed)','')
    if old in ('or','and','not'): old=' '+old+' ';new=' '+new+' '
    assert old in body[at],row
    body[at]=body[at].replace(old,new,1)
    changed={name:'\n'.join(body)+'\n'}
    for _ in range(len(funcs)):
        keys=list(changed)
        for caller,src in funcs.items():
            if caller not in changed and any(key+'(' in src for key in keys):
                changed[caller]=src
        if len(keys)==len(changed): break
    # Copy just the path from this test to the mutated function.
    needed=[key for key in changed if key+'(' in test]
    assert needed,row
    for key in needed:
        for callee in changed:
            if callee+'(' in changed[key] and callee not in needed: needed.append(callee)
    text='\n'.join(changed[key] for key in needed)+'\n'+test
    for key in needed:
        text=re.sub(r'\b'+key+r'\(',f'{key}_variant_{index}(',text)
    return text.replace('fn test_',f'fn test_fault_{index}_')

def check(laser,work,code):
    funcs=definitions(code)
    edits=list(cases(code))
    programs=[variant(funcs,row,t,i) for i,(row,t) in enumerate(edits)]
    (work/'faults.lsrk').write_text(code+'\n'.join(programs).expandtabs(2))
    p=subprocess.run([laser,'test','faults.lsrk','--json'],cwd=work,text=True,stdout=subprocess.PIPE)
    result=json.loads(p.stdout)
    if p.returncode!=1 or result['failed']!=len(edits) or result['passed'] or result['entries'][0]['status']!='complete':
        print(result['entries'][0].get('error'))
        print([t for t in result['entries'][0]['tests'] if t['status']!='failed'])
        raise RuntimeError('faults escaped or failed to execute')
    return result['failed']
