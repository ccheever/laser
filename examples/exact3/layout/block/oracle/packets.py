"""Group checks for native slice exchanges. Compare every result word."""
from pathlib import Path
import json, lzma, struct, re, hashlib
from collections import Counter
from run import tmp, run, laser
from replay import execute,generate

def collect(data,words):
    rows=set()
    cases={}
    parts=re.split(rb'(?m)^test ([\w:]+) \.\.\. ',data)
    for name,part in zip(parts[1::2],parts[2::2]):
        for m in re.finditer(b'LBFx',part):
            pos=m.end()
            n=struct.unpack_from('<I',part,pos)[0]*4
            assert part[pos+4+n:pos+8+n]==b'LB!!'
            assert n>words*4
            rows.add(part[pos+4:pos+4+n])
            key=name.decode()
            cases[key]=cases.get(key,0)+1
    assert sum(cases.values())==data.count(b'LBFx') and rows
    ordered=sorted(rows,key=lambda r:(r[0],len(r),r))
    raw=b''.join(struct.pack('<I',len(r)-words*4)+r for r in ordered)
    return raw,dict(by_case=cases,observed=sum(cases.values()),distinct=len(rows),
             operations=dict(Counter(r[0] for r in ordered)),sha256=hashlib.sha256(raw).hexdigest())

def wasm(name,source,raw,words,tag="check",bad=False):
    path=tmp/(tag+".lsrk")
    path.write_text(source)
    out=path.with_suffix(".wasm")
    args=["--force-all-checks"] if tag=="forced" else []
    if name=="shaping": args+=["--wasm-ld-arg=-zstack-size=262144"]
    r=json.loads(run(laser,"build",path,"--target=wasm32","--release","--lean",*args,"-o",out,"--json"))
    cases=tmp/(tag+".bin")
    cases.write_bytes(raw)
    data=run("node","oracle/packets.mjs",out,cases,name,words,fail=bad)
    if bad:
        assert b"AssertionError" in data
        return True
    return dict(matched=int(data),approved=r["lean_approved"],residual=r["lean_total"]-r["lean_approved"],size=out.stat().st_size)

def replay(name,program,raw,words,batch=90):
    # Delta-code successive input bytes. The fixed array is sized to
    # the largest captured test row. No production bound depends on it.
    pos,largest,packets=0,0,[]
    while pos<len(raw):
        n=struct.unpack_from("<I",raw,pos)[0]
        largest=max(n,largest)
        pos+=4
        packets.append((raw[pos:pos+n],struct.unpack_from("<"+str(words)+"I",raw,pos+n)))
        pos+=n+words*4
    assert pos==len(raw)
    body=f"""
fn lb_{name}_replay(data: Slice[u8]) -> bool:
	facets no_gc, fuel
	var row: FixedArray[u8,{largest}]=fixed_new()
	var reply: FixedArray[u32,{words}]=fixed_new()
	var expected: FixedArray[u32,{words}]=fixed_new()
	var pos: u32=0
	while pos<data.len:
		let size=data.read_u32_le(pos)
		let edits=data.read_u32_le(pos+4)
		pos+=8
		for j in 0..<edits:
			let index=data.read_u32_le(pos)
			row[index]=data[pos+4]
			pos+=5
		let count=data.read_u32_le(pos)
		pos+=4
		for j in 0..<count:
			let index=data.read_u32_le(pos)
			expected[index]=data.read_u32_le(pos+4)
			pos+=8
		if not lb_{name}_call(row: row.as_slice().take(size),edit dst: reply.as_mut_slice()): return false
		for j in 0..<{words}:
			if reply[j]!=expected[j]: return false
	return pos!=0
"""
    tests=[]
    for i in range(0,len(packets),batch):
        raw=bytearray()
        prior=bytearray(largest)
        reply=[0]*words
        for row,answer in packets[i:i+batch]:
            edits=[struct.pack("<IB",j,x) for j,x in enumerate(row) if x!=prior[j]]
            changes=[struct.pack("<II",j,x) for j,x in enumerate(answer) if x!=reply[j]]
            raw.extend(struct.pack("<II",len(row),len(edits))+b"".join(edits))
            raw.extend(struct.pack("<I",len(changes))+b"".join(changes))
            prior[:len(row)]=row
            reply=answer
        tests.append(generate(raw,len(raw),"lb_"+name+"_replay").replace("test_lb_g_0","test_lb_g_"+str(i)))
    return execute(name+"_replay",program+body+"".join(tests),len(tests)+program.count("pub fn test_"))

def record(name,extra=True):
    import runpy
    from run import workspace,suite
    directory=tmp/"collector"
    directory.mkdir(exist_ok=True)
    run("rustc","--edition=2021","-O","--crate-type","rlib","--crate-name","lb_native",
        "oracle/collect.rs","--out-dir",directory)
    work=workspace("reference")
    runpy.run_path(name+"/oracle/overlay.py")["install"](work,True,extra)
    return suite("reference","block",directory)

def validate(name,program,raw,words,changes):
    checks=dict(three_arms=replay(name,program,raw,words,360 if name in ('lines','frame') else 90))
    for tag in ("release","forced"):
        checks[tag]=wasm(name,program,raw,words,tag)
    changes_run={}
    for key,(before,after) in changes.items():
        assert program.count(before)==1,(key,program.count(before))
        print("Mutation",key,flush=True)
        wasm(name,program.replace(before,after),raw,words,"negative",True)
        changes_run[key]=dict(before=before,after=after,refused=True)
    checks["mutations"]=changes_run
    return checks

def native(name,entries,counts,extras):
    import platform
    from run import owner,workspace,suite,binding,compiler_pin
    from groups import combined
    owner.mkdir(exist_ok=True)
    build=combined()
    r=dict(exact3_pin="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",compiler_pin=compiler_pin(),
           host=platform.platform(),rustc=run("rustc","--version").decode().strip(),
           rung1=dict(lean=build["lean_ir"],production=build["production"],sha256=build["sha256"]))
    link=binding(combined=True)
    root=workspace("parity")/"layout/block/src"
    for file,entry in entries:
        path=root/(file+".rs")
        code=path.read_text()
        assert code.count("fn "+entry+"(")==1
        i=code.index("{",code.index("fn "+entry+"("))+1
        path.write_text(code[:i]+f'eprintln!("lb-{name} {entry}");'+code[i:])
    integrated={}
    for package in ("block","parity"):
        stats,log=suite("parity",package,link)
        hits={entry:log.count(f"lb-{name} {entry}".encode()) for file,entry in entries}
        assert sum(hits.values())>0,(package,hits)
        integrated[package]=dict(**stats,crossings=hits)
    assert all(integrated["block"]["crossings"].values())
    assert integrated["block"]["passed"]+extras==counts["passed"]
    assert integrated["block"]["ignored"]==counts["ignored"]
    r["rung3"]=integrated
    return r,link

def refuse(link,probe):
    stock=probe("reference",None)
    adapter=probe("parity",link)
    assert stock.keys()==adapter.keys()
    for name,values in adapter.items():
        assert stock[name]["true"]==stock[name]["false"]==values["false"]!=values["true"],(name,stock,adapter)
    return adapter
