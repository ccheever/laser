"""Check the six admission faults that motivated private boundary tests."""
import json
import join

def run_seeds(work,laser,run,record):
    provider,local=join.admission().split('// Native admission',1)
    local='// Native admission'+local
    test=join.read('oracle/admission_private')
    variants=[
        (7,'alias==PLAN_NONE','true'),
        (10,'+','-'),
        (19,'false','true'),
        (22,'cp_bytecode_command(name: data.tail(name.offset).take(name.len), argc: ins.second, kind: 4)','true'),
        (30,'result.len<10','false'),
        (30,'<<','>>')]
    sources=[provider]
    for n,(line,before,after) in enumerate(variants):
        lines=local.splitlines()
        assert lines[line-1].count(before)==1
        lines[line-1]=lines[line-1].replace(before,after)
        variant='\n'.join(lines)+'\n'+test
        sources.append(variant.replace('apple_',f'apple_fault{n}_'))
    path=work/'challenges.lsrk'
    path.write_text('\n'.join(sources))
    outcome=json.loads(run([laser,'test',path,'--json'],fail=True,rung=2))
    assert outcome['failed']==len(variants),outcome
    record['admission_challenges']={'faults':variants,'failed_as_required':outcome['failed']}
