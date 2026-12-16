"""The control keeps the identity bytes intact and alters the reported spelling."""
import json

def controls(run,oracle,w):
    original=json.loads((oracle/'schedule.json').read_text())[0]
    src=(oracle/'adapter/schedule.rs').read_text()
    first=src.index('        let file = k::xcli_fix_name_load(')
    end=src.index('        (std::str::from_utf8(written)',first)
    # Use a well-formed alternate file with the same resolved path.
    fallback='''        let at=self.link(index).file as usize;
        let n=u32::from_le_bytes(self.names[at..at+4].try_into().unwrap()) as usize;
        let identity=&self.names[at+4..at+4+n];
        let written=b"control";
'''
    counts={}
    for name,pos in [('skip',first),('replace',end)]:
        (w/'schedule.rs').write_text(src[:pos]+fallback+src[end:])
        run.link(w/'drive.rs','control_drive','--cfg','typed','-L','.','-lstatic=manual')
        actual=json.loads(run.run(w/'control_drive'))[0]
        assert len(original)==len(actual)
        counts[name]=sum(a[4]!=b[4] for a,b in zip(original,actual))
        assert counts[name]==sum(bool(a[3]) for a in original)>0
    (w/'schedule.rs').write_text(src)
    run.report['file_name_controls']=counts
    print('File name controls',counts,flush=True)

def replay(oracle):
    from replay import lit
    from order import string
    cases=[]
    rows,paths=json.loads((oracle/'schedule.json').read_text())
    names=[(row[4],row[5]) for plan in rows for row in plan[3]]
    for i,(written,identity) in enumerate(dict.fromkeys(names)):
        raw=string(identity)+string(written)
        at=4+len(string(identity))
        limit=4+len(raw)
        cases.append(f"""pub fn test_fix_file_name_{i}() -> bool:
	facets fuel
	var data: FixedArray[u8,{limit}]=fixed_new()
	let f=xcli_fix_name_store(at: 4,identity: {lit(identity)},written: {lit(written)},edit dst: data.as_mut_slice())
	if f.identity!=4 or f.written!={at} or f.end!={limit}: return false
	if not data.as_slice().eq_at(4,{lit(raw)}): return false
	let b=xcli_fix_name_load(data: data.as_slice(),at: 4)
	return b.identity==4 and b.written=={at} and b.end=={limit}""")
    return '\n'+'\n'.join(cases)+'\n'
