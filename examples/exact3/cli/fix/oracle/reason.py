import json
from struct import unpack_from
from replay import lit
from vectors import cases
from order import words

def payloads(run,w,executable):
    results=[json.loads(row) for row in run.run(w/executable,'payloads').splitlines()]
    assert len(results)==4007
    return results

def controls(run,oracle,w):
    expected=payloads(run,w,'harvest')
    assert expected==payloads(run,w,'typed')
    target=w/'typed_model/model.rs'
    src=target.read_text()
    start=src.index('    let reason=crate::bridge::library::xcli_reason_store(')
    end=src.index('    assert_eq!(reason.end',start)
    fallback='''    d.truncate(at);
    let append=|d:&mut Vec<u8>,bytes:&[u8]| {
        let offset=d.len() as u32;
        d.extend((bytes.len() as u32).to_le_bytes());
        d.extend(bytes);
        offset
    };
    let reason=crate::bridge::library::XcliFixReason {
        id:append(d,name),detail:append(d,b"control"),title:append(d,title),
        category:r.id.class as u32,severity:r.id.severity as u32,end:d.len() as u32,
    };
'''
    changes={}
    for name,pos in [('skip',start),('replace',end)]:
        target.write_text(src[:pos]+fallback+src[end:])
        run.link(w/'harvest.rs','control_reason','--cfg','typed','-L','.','-lstatic=manual')
        actual=payloads(run,w,'control_reason')
        assert all(a[1]==b[1] for a,b in zip(actual,expected))
        count=sum(a[0]!=b[0] for a,b in zip(actual,expected))
        assert count==sum(any(item['reason'] is not None for item in row['items']) for row,_ in expected)>0
        changes[name]=count
    target.write_text(src)
    run.report['reason_controls']=changes
    print('Reason controls',changes,flush=True)

def items(oracle):
    for _,raw,_ in cases(oracle):
        def word(at):
            return unpack_from('<I',raw,at)[0]
        def string(at):
            return raw[at+4:at+4+word(at)]
        for j in range(word(word(0))):
            at=word(word(0)+4+4*j)
            yield (unpack_from('<14I',raw,at),string)

def data(oracle):
    seen=set()
    for row,string in items(oracle):
        if row[2]<2:continue
        fields=(string(row[3]),string(row[4]),string(row[9]),row[7],row[8])
        if fields in seen:continue
        seen.add(fields)
        yield [*map(list,fields[:3]),*fields[3:]]

def replay(oracle):
    tests=[]
    for j,(name,detail,title,category,severity) in enumerate(data(oracle)):
        raw=b''.join(words(len(s))+bytes(s) for s in (name,detail,title))
        end=len(raw)+1
        tests.append(f"""pub fn test_fix_reason_{j}() -> bool:
	facets fuel
	var dst: FixedArray[u8,{end}]=fixed_new()
	let row=xcli_reason_store(at: 1,id: {lit(bytes(name))},detail: {lit(bytes(detail))},title: {lit(bytes(title))},category: {category},severity: {severity},edit dst: dst.as_mut_slice())
	if row.id!=1 or row.detail!={5+len(name)} or row.title!={9+len(name)+len(detail)} or row.end!={end}: return false
	return row.category=={category} and row.severity=={severity} and dst.as_slice().eq_at(1,{lit(raw)})""")
    return '\n'+'\n'.join(tests)+'\n'
