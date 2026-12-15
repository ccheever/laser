"""Require an independent effect for each returned key and status in the native driver."""
from copy import deepcopy
import json, shutil

def records(overlay, work, args, run, reference):
    folder=work/'record_probe'
    folder.mkdir(exist_ok=True)
    driver=folder/'main.rs'
    shutil.copyfile('oracle/adapter/record_probe.rs',driver)
    body=(overlay/'build.rs').read_text()
    want=[row for row in map(json.loads,reference.splitlines()) if row[0]=='build']
    assert {row[1] for row in want}=={0,1,2}
    assert {row[5] for row in want if row[1]==1}=={False,True}

    def compile_driver(source, label):
        (folder/'build.rs').write_text(source)
        binary=work/label
        run(*args,'--extern','sw_abi='+str(work/'libsw_abi.rlib'),driver,'-o',binary)
        assert read(binary)==want,label
        return binary

    def read(binary,*options):
        rows=run(binary,*options).stdout.splitlines()
        return [row for row in map(json.loads,rows) if row[0]=='build']

    def perturb(binary,index,field):
        rows=read(binary,str(index),field)
        assert len(rows)==len(want) and rows[:index]==want[:index]
        target=deepcopy(want[index])
        record=target[-1]
        if field.startswith('status'):
            step=record['steps'][int(field[-1])]
            step['status']={'rebuilt':'reused','reused':'rebuilt'}[step['status']]
        else:
            assert record[field] and not record[field].startswith('X')
            record[field]='X'+record[field][1:]
        if rows[index]==want[index]:
            raise AssertionError('ignored K '+field)
        assert rows[index]==target,(index,field,rows[index],target)

    original=compile_driver(body,'record_original')
    probes=[]
    for i,row in enumerate(want):
        fields=['key','status0']
        if row[-1]['previous_key'] is not None: fields.append('previous_key')
        if len(row[-1]['steps'])==2: fields.append('status1')
        for field in fields:
            perturb(original,i,field)
            probes.append([i,field])

    # Both seeded adapters call K and agree with the stock records until
    # the corresponding ABI output is changed. Test every affected field.
    start=body.index('    let (key, previous) = bytes.split_at(')
    end=body.index('    record.steps =',start)
    keys=body[:start]+'''    record.previous_key = (op != 0).then(|| record.key.clone());
    if op != 2 { record.key = fresh.to_owned(); }
'''+body[end:]
    status='[BuildStatus::Rebuilt, BuildStatus::Reused][step[1] as usize]'
    assert body.count(status)==1 and body.count('.map(|step|')==1
    statuses=body.replace('.map(|step|','.enumerate().map(|(i, step)|').replace(status,
        '''if op == 2 || op == 3 || (op == 1 && i == 1 && !reopened) {
                    BuildStatus::Reused
                } else { BuildStatus::Rebuilt }''')
    rejected={}
    for name,source in [('keys',keys),('statuses',statuses)]:
        binary=compile_driver(source,'record_discard_'+name)
        rejected[name]=[]
        for i,field in probes:
            if field.startswith('status') != (name=='statuses'): continue
            try:
                perturb(binary,i,field)
            except AssertionError as e:
                if str(e)!='ignored K '+field: raise
                rejected[name].append([i,field])
            else:
                raise AssertionError((name,i,field,'accepted Rust fallback'))
        assert rejected[name]
    return dict(records=len(want),observed=probes,discarded_outputs_detected=rejected)
