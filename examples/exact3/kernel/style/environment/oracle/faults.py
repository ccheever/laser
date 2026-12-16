"""One independent three-arm run per fault, with a matching positive control."""
import csv
import json
from focus import focus
from test_report import complete


def mutation_pass(c,group,body,fixture):
    full=c.work/'env_control.lsrk'
    def positive(path,src):
        path.write_text(src)
        result=json.loads(c.run(c.laser,'test',path,'--json'))
        complete(result,[path])
        assert result['ok'] and result['passed'] and result['arms']==c.arms
        assert len(result['entries'])==1 and result['entries'][0]['status']=='complete'
        return result['passed']
    count=positive(full,body+'\n'+fixture)
    jobs=[]
    controls={}
    with (group.here/'mutations.tsv').open() as stream:
        for name,a,b in csv.reader(stream,delimiter='\t'):
            scope={'callback':'callbacks','project':'project','snap':'snapshot','name':'names','session':'names','browser':'browser',
                   'measure':'resolve','font':'resolve','typed':'typed','reader':'readers','cmp':'pool'}.get(name.split('_')[0],'core')
            if scope not in controls:
                if scope=='pool':
                    cases=fixture[fixture.index('fn test_ks_comparison_pool('):]
                elif scope=='core':
                    cases=fixture[fixture.index('fn ks_env_float_eq('):]
                else:
                    cases=group.tests(scope)
                marker='\n// End of environment declarations.\n'
                program=focus(body+marker,marker,cases)
                positive(c.work/('env_'+scope+'_control.lsrk'),program+cases)
                controls[scope]=program,cases
            program,cases=controls[scope]
            assert program.count(a)==1 and a!=b,(name,program.count(a))
            path=c.work/('env_fault_'+name+'.lsrk')
            path.write_text(program.replace(a,b)+cases)
            jobs.append((name,path))
    print(count,'tests, running',len(jobs),'mutations',flush=True)
    def negative(laser,action,path,*args,**kwargs):
        raw=c.run(laser,action,path,*args,**kwargs)
        complete(json.loads(raw),[path],refused=True)
        return raw
    refused=c.writers.refuse(jobs,negative,c.laser,c.arms)
    return dict(tests=count,arms=c.arms,refused=refused)
