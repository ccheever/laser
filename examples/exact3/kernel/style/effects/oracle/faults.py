"""Run each fault against a positive control for the same selected cases."""
import csv,json
import sweep


def mutation_pass(c,group,body,fixture):
    jobs=[]
    controls={}
    def positive(name,code):
        path=c.work/('fx_positive_'+name+'.lsrk')
        path.write_text(code)
        result=json.loads(c.run(c.laser,'test',path,'--json'))
        assert result['arms']==c.arms and result['passed']>0
        return result['passed']
    count=positive('all',body+'\n'+fixture)
    units=[group.here.parent/p for p in (group.here.parent/'SOURCES.txt').read_text().splitlines()]
    with (group.here/'mutations.tsv').open() as stream:
        for name,a,b in csv.reader(stream,delimiter='\t'):
            if name=='rotate':
                # The shared dispatch also tests these two modes.
                suffix=':\n\t\tvar a: FixedArray[f32,4]'
                a,b=a+suffix,b+suffix
            assert body.count(a)==1 and a!=b,name
            unit,=[p for p in units if a in p.read_text()]
            if unit not in controls:
                src=sweep.replay(unit)
                positive(unit.stem,src)
                controls[unit]=src
            src=controls[unit]
            if src.count(a)!=1 or name=='web':
                src=body+'\n'+fixture
            assert src.count(a)==1,name
            path=c.work/('fx_fault_'+name+'.lsrk')
            path.write_text(src.replace(a,b))
            jobs.append((name,path))
    print(count,'tests, running',len(jobs),'faults',flush=True)
    refused=c.writers.refuse(jobs,c.run,c.laser,c.arms)
    return dict(tests=count,arms=c.arms,refused=refused)
