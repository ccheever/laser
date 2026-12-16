from replay import lit
from reason import items,payloads
from order import words

def controls(run,oracle,w):
    expected=payloads(run,w,'harvest')
    assert expected==payloads(run,w,'typed')
    target=w/'typed_model/model.rs'
    src=target.read_text()
    start=src.index('    let saved=crate::bridge::library::xcli_written_store(')
    end=src.index('    assert_eq!(saved.end',start)
    fallback='''    d.truncate(at);
    d.extend(7u32.to_le_bytes());
    d.extend(b"control");
    let saved=crate::bridge::library::XcliFixWritten {
        revision:at as u32,low:42,high:77,end:d.len() as u32,
    };
'''
    changes={}
    for name,pos in [('skip',start),('replace',end)]:
        target.write_text(src[:pos]+fallback+src[end:])
        run.link(w/'harvest.rs','control_written','--cfg','typed','-L','.','-lstatic=manual')
        actual=payloads(run,w,'control_written')
        count=sum(a[1]!=b[1] for a,b in zip(actual,expected))
        assert count==sum(bool(parts) for _,parts in expected)>0
        changes[name]=count
    target.write_text(src)
    run.report['written_controls']=changes
    print('Written controls',changes,flush=True)

def data(oracle):
    seen=set()
    for row,string in items(oracle):
        if row[2]>=2:continue
        fields=(string(row[4]),row[5],row[6])
        if fields in seen:continue
        seen.add(fields)
        yield list(fields[0]),fields[1],fields[2]

def replay(oracle):
    tests=[]
    for j,(rev,lo,hi) in enumerate(data(oracle)):
        n=len(rev)+5
        tests.append(f"""pub fn test_fix_written_{j}() -> bool:
	facets fuel
	var dst: FixedArray[u8,{n}]=fixed_new()
	let count=(as_u64({hi})<<32)|as_u64({lo})
	let w=xcli_written_store(at: 1,revision: {lit(bytes(rev))},bytes: count,edit dst: dst.as_mut_slice())
	if w.revision!=1 or w.low!={lo} or w.high!={hi} or w.end!={n}: return false
	return xcli_written_size(w:)==count and dst.as_slice().eq_at(1,{lit(words(len(rev))+bytes(rev))})""")
    return '\n'+'\n'.join(tests)+'\n'
