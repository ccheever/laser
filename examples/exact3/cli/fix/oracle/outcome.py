import json
from replay import lit

def controls(run,oracle,w):
    expected=json.loads((oracle/'decisions.json').read_text())
    schedules=json.loads((oracle/'schedule.json').read_text())[0]
    src=(oracle/'adapter/file.rs').read_text()
    a=src.index('        let result=k::xcli_outcome_get(')
    b=src.index('        let data=if result.id',a)
    empty='        let result=k::XcliFixOutcome{tag:0,id:0,start:0,size:0,low:0,high:0};\n'
    changes={}
    for name,pos in [('skip',a),('replace',b)]:
        (w/'file_host.rs').write_text(src[:pos]+empty+src[b:])
        run.link(w/'decide.rs','control_outcome','--cfg','typed','-L','.','-lstatic=manual')
        actual=json.loads(run.run(w/'control_outcome'))
        assert len(actual)==len(expected)
        count=sum(left[6:10]!=right[6:10] for left,right in zip(expected,actual))
        assert count==len(expected)>0
        assert all(a[:6]==b[:6] and a[10:]==b[10:] for a,b in zip(expected,actual))
        run.link(w/'drive.rs','drive_outcome','--cfg','typed','-L','.','-lstatic=manual')
        rows=json.loads(run.run(w/'drive_outcome'))[0]
        assert len(rows)==len(schedules)
        changed=sum(left[4]!=right[4] for left,right in zip(schedules,rows))
        assert changed==sum(bool(left[3]) for left in schedules)>0
        assert all(a[:4]==b[:4] and a[5:]==b[5:] for a,b in zip(schedules,rows))
        changes[name]=dict(decisions=count,schedules=changed)
    (w/'file_host.rs').write_text(src)
    run.report['outcome_controls']=changes
    print('Outcome controls',changes,flush=True)

def data(oracle):
    for row in json.loads((oracle/'decisions.json').read_text()):
        tag,reason,value,count=row[6:10]
        yield tag,reason,list(value.encode()),count

def replay(oracle):
    tests=[]
    for j,(tag,reason,raw,count) in enumerate(data(oracle)):
        n=len(raw)
        tests.append(f"""pub fn test_fix_outcome_{j}() -> bool:
	facets fuel
	var state: FixedArray[u64,6]=fixed_new()
	state[0]=5
	state[1]={n}
	state[2]={tag}
	state[3]={reason}
	state[5]={count}
	let payload={lit(bytes(raw))}
	var data: FixedArray[u8,{max(n,1)}]=fixed_new()
	var table: FixedArray[u32,6]=fixed_new()
	var s=xcli_outcome_open()
	if not xcli_outcome_save(edit s:,state: state.as_slice(),payload:,edit table: table.as_mut_slice(),edit data: data.as_mut_slice()): return false
	if s.count!=1 or s.used!={n} or not data.as_slice().eq_at(0,payload): return false
	let item=XcliFixItem(ask: 0,group: 1,detail: 0)
	let row=xcli_outcome_get(s:,table: table.as_slice(),item:,tail: b"")
	return row.tag=={tag} and row.id=={reason} and row.start==0 and row.size=={n} and row.low=={count} and row.high==0""")
    return '\n'+'\n'.join(tests)+'\n'
