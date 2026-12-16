from integration import stage,work,src,suite,tree,rust
from trace import run_cases,install
import json,re

def run(label):
    stage()
    if label=='adapter':install(src,work)
    for p in (rust/'contract/cli/tests').rglob('*.rs'):
        assert p.read_bytes()==(tree/p.relative_to(rust)).read_bytes()
    result=suite(label)
    cases=run_cases(label)
    (work/(label+'.json')).write_text(json.dumps(result))
    return result,cases

def compare():
    stock,left=run('stock')
    adapter,right=run('adapter')
    return summarize(stock,left,adapter,right)

def summarize(stock,left,adapter,right):
    assert set(left)==set(right) and not any(r['calls'] for r in left.values())
    fields=['exit','counts','failures','targets','dependent','stack_overflow']
    changes=[k for k in fields if stock[k]!=adapter[k]]
    for key in ('total','counts','aborted','failures'):
        if stock['it'][key]!=adapter['it'][key]:changes.append('it.'+key)
    modules={}
    failures={}
    for name,row in sorted(right.items()):
        if row['exit']!=left[name]['exit']:changes.append(name)
        m=modules.setdefault(name.split('::')[0],dict(total=0,passed=0,called=0,parsed=0,scaled=0,covered=0))
        m['total']+=1
        m['passed']+=int(row['exit']==0)
        m['called']+=int(bool(row['calls']))
        m['parsed']+=int(row['designs']>0)
        m['scaled']+=int(row['scales']>0)
        m['covered']+=int(row['scales']>0 or row['designs']>0 or bool(row['calls']))
        if row['exit']:
            failures[name]=re.sub(r'\(\d+\) panicked','panicked',row['output'])
    for k in ('forma_describe_library','forma_serve_explain'):
        assert modules[k]['total']==modules[k]['called']==modules[k]['passed']
    assert modules['forma_serve_packages']['called']>=22
    assert modules['forma_serve_packages']['covered']==modules['forma_serve_packages']['total']
    assert all(m['covered']==m['total'] for m in modules.values()),modules
    assert all(m['scaled']==m['total'] for m in modules.values())
    assert sum(m['parsed'] for m in modules.values())>=80
    observed={k for row in right.values() for k in row['calls']}
    assert {'28','29','30'}<=observed,observed
    return dict(scales={n:v['scales'] for n,v in sorted(right.items()) if v['scales']},
                scale_comparisons=sum(v['scales'] for v in right.values()),
                designs={n:v['designs'] for n,v in sorted(right.items()) if v['designs']},
                design_comparisons=sum(v['designs'] for v in right.values()),
                stock=stock,adapter=adapter,differences=changes,assigned=modules,
                command="cargo test --locked --offline -p contract --test it --no-run --message-format=json, then it --list MODULE and it --exact NAME --test-threads=1",
                calls={n:v['calls'] for n,v in sorted(right.items()) if v['calls']},assigned_failures=failures,
                passed=stock['exit']==adapter['exit']==0 and not failures and not changes)
if __name__=='__main__':
    result=compare()
    (work/'comparison.json').write_text(json.dumps(result,indent=2))
    print('Differences',result['differences'])
