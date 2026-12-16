import json
from replay import lit
from order import words,string,transfers

def controls(run,oracle,w):
    rows=json.loads((oracle/'schedule.json').read_text())[0]
    src=(oracle/'adapter/schedule.rs').read_text()
    a=src.index('    let list = k::xcli_item_index')
    b=src.index('    assert!(list.used>0);',a)
    empty='    let list=k::XcliFixItems {count:0,used:4};\n'
    changes={}
    for name,pos in [('skip',a),('replace',b)]:
        (w/'schedule.rs').write_text(src[:pos]+empty+src[b:])
        run.link(w/'drive.rs','control_item','--cfg','typed','-L','.','-lstatic=manual')
        actual=json.loads(run.run(w/'control_item'))[0]
        assert len(actual)==len(rows)
        count=sum(left[4]!=right[4] for left,right in zip(rows,actual))
        assert count==sum(bool(left[3]) for left in rows)>0
        assert all(a[:4]==b[:4] and a[5:]==b[5:] for a,b in zip(rows,actual))
        changes[name]=count
    (w/'schedule.rs').write_text(src)
    run.report['item_controls']=changes
    print('Item controls',changes,flush=True)

def data(oracle):
    for row in json.loads((oracle/'schedule.json').read_text())[0]:
        completed={}
        tail=words(len(row[3]))
        links=[]
        for i,(request,answer) in enumerate(zip(row[3],row[4])):
            if request[3]==0:
                group=completed.setdefault(request[5],len(completed)+1)
                links.append([len(tail),i,group,0])
                tail+=words(group)
            else:
                links.append([len(tail),i,0,len(tail)+4])
                tail+=words(0)+string(answer[4])
        assert transfers(row)[3].endswith(tail)
        yield len(completed),list(tail),links

def replay(oracle):
    tests=[]
    for j,(groups,tail,links) in enumerate(data(oracle)):
        n=len(links)
        tests.append(f"""pub fn test_fix_item_{j}() -> bool:
	facets fuel
	let tail={lit(bytes(tail))}
	var slots: FixedArray[u32,{max(n,1)}]=fixed_new()
	let s=XcliFixAsks(count: {n},bound: {n},used: 4)
	let items=xcli_item_index(s:,groups: {groups},tail:,edit slots: slots.as_mut_slice())
	if items.count!={n} or items.used!={len(tail)}: return false""")
        for off,i,group,detail in links:
            tests.append(f"""	let a{i}=xcli_item_get(s: items,tail:,slots: slots.as_slice(),index: {i})
	if slots[{i}]!={off} or a{i}.ask!={i} or a{i}.group!={group} or a{i}.detail!={detail}: return false""")
        tests.append('\treturn true')
    return '\n'+'\n'.join(tests)+'\n'
