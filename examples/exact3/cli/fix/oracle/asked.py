import json
from replay import lit
from order import string,words,transfers

def controls(run,oracle,w):
    rows=json.loads((oracle/'schedule.json').read_text())[0]
    src=(oracle/'adapter/schedule.rs').read_text()
    a=src.index('    let state = k::xcli_asked_open')
    b=src.index('    assert_eq!(state.used,4);',a)
    empty='''    let state=k::XcliFixAsks {count:0,bound:0,used:4};
    loan.fill(0);
'''
    changes={}
    for name,pos in [('skip',a),('replace',b)]:
        (w/'schedule.rs').write_text(src[:pos]+empty+src[b:])
        run.link(w/'drive.rs','control_asked','--cfg','typed','-L','.','-lstatic=manual')
        actual=json.loads(run.run(w/'control_asked'))[0]
        assert len(actual)==len(rows)
        count=sum(left[4]!=right[4] for left,right in zip(rows,actual))
        assert count==sum(bool(left[3]) for left in rows)>0
        changes[name]=count
    (w/'schedule.rs').write_text(src)
    run.report['asked_controls']=changes
    print('Edit link controls',changes,flush=True)

def data(oracle):
    for row in json.loads((oracle/'schedule.json').read_text())[0]:
        _,schedule,groups,_=transfers(row)
        raw=schedule[4+len(row[2])*8:]
        store=bytearray()
        links=[]
        for record,fix,edit,level,written,identity in row[3]:
            links.append([record,fix,edit,level,len(store)])
            store+=string(identity)+string(written)
        yield list(raw),list(groups),list(store),links

def replay(oracle):
    tests=[]
    for j,(order,groups,store,links) in enumerate(data(oracle)):
        tests.append(f"""pub fn test_asked_{j}() -> bool:
	facets fuel
	let order={lit(bytes(order))}
	let names={lit(bytes(store))}
	var buf: FixedArray[u8,{len(groups)}]=fixed_new()
	var files: FixedArray[u32,{max(len(links),1)}]=fixed_new()
	var s=xcli_asked_open(order:,edit groups: buf.as_mut_slice())
	if s.used!=4 or s.count!={len(links)}: return false""")
        for i,(record,fix,edit,level,at) in enumerate(links):
            tests.append(f"""	if not xcli_asked_bind(edit s:,order:,names:,at: {at},edit files: files.as_mut_slice(),edit groups: buf.as_mut_slice()): return false
	let row{i}=xcli_asked_get(s:,order:,files: files.as_slice(),index: {i})
	if row{i}.record_id!={record} or row{i}.fix_id!={fix} or row{i}.edit_id!={edit} or row{i}.level!={level} or row{i}.file!={at}: return false""")
        tests.append(f'\treturn s.used=={len(groups)} and s.bound=={len(links)} and buf.as_slice().eq_at(0,{lit(bytes(groups))})')
    return '\n'+'\n'.join(tests)+'\n'
