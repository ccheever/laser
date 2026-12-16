def literal(data):
    if isinstance(data, str):
        data = data.encode()
    return 'b"' + ''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in data or []) + '"'

def flag(value):
    return str(bool(value)).lower()

def output(name,call,data):
    expected=literal(data)
    n=len(data.encode() if isinstance(data,str) else data)
    sep=", " if "(" in call and not call.endswith("(") else ""
    source=f"""
pub fn test_{name}() -> bool:
	var dst: FixedArray[u8,{max(n,1)}]=fixed_new()
	let count={call}{sep}edit dst: dst.as_mut_slice())
	if count!={n} or not dst.as_slice().eq_at(0,{expected}): return false
"""
    if n>1:
        source+=f"""	var short: FixedArray[u8,{n-1}]=fixed_new()
	short[0]=91
	let credit={call}{sep}edit dst: short.as_mut_slice())
	if credit!=-{n} or short[0]!=91: return false
"""
    return source+"	return true\n"

def private(data):
    for i,(_,callback,header,sources) in enumerate(data["choices"]):
        for part,answer in enumerate([header,*[sources[0] if sources else ""],callback or "",""]):
            yield output(f"choice_{i}_{part}",f"at_auth_prepare(present: {flag(callback!=None)}, part: {part}, callback: {literal(callback)}",answer)
    for i,(callback,expected) in enumerate(data["hooks"]):
        yield output(f"hook_{i}",f"at_auth_hooks(callback: {literal(callback)}",expected)
    yield output("delivery_header","at_delivery_header(",data["header"])
    for i,tag in enumerate(data["tags"]):
        yield f"""
pub fn test_tag_{i}() -> bool:
	return at_delivery_hooks(enabled: {flag(i&1)}, origin: {flag(i&2)}, account: {flag(i&4)}, probe: {flag(i&8)})=={tag}
"""
    for i,(unit,on,args) in enumerate(data["links"]):
        for sim in [False,True]:
            head=["aarch64-apple-ios"+("-sim" if sim else ""), unit]
            for slot,answer in enumerate((head+args+[""]) if on else [""]*10):
                yield output(f"link_{i}_{int(sim)}_{slot}", f'at_{unit}_link(enabled: {flag(on)}, simulator: {flag(sim)}, slot: {slot}, archive: {literal("dir/é.a")}',answer)
    yield """
pub fn test_invalid_text() -> bool:
	var dst: FixedArray[u8,16]=fixed_new()
	if at_auth_hooks(callback: b"\\xff", edit dst: dst.as_mut_slice())!=-1: return false
	if at_auth_prepare(present: true, part: 0, callback: b"\\xff", edit dst: dst.as_mut_slice())!=-1: return false
	return at_delivery_record(enabled: true, carrier: false, launch: false, name: b"\\xff", plan: b"", ibc: b"", exls: b"", edit dst: dst.as_mut_slice())==-1
"""

def archives(data):
    for i,(unit,stream,answer) in enumerate(data['archives']):
        lib='exact_apple_'+unit.replace('-','_')
        test=output(f"archive_{i}",f"at_distribution_artifact(stream: {literal(stream)}, library: {literal(lib)}, edit scratch: scratch.as_mut_slice()",answer or "")
        yield test.replace('var dst:',f'var scratch: FixedArray[u8,{max(len(stream.encode()),1)}]=fixed_new()\n\tvar dst:')
    for i,(unit,target,base,mode,directory,argv,lib) in enumerate(data["recipes"]):
        yield output(f"dir_{i}",f"at_distribution_directory(mode: {mode}, base: {literal(base)}, unit: {literal(unit)}",directory)
        for j,arg in enumerate(argv+[lib,""]):
            yield output(f"arg_{i}_{j}",f"at_delivery_build_archive(slot: {j}, target: {literal(target)}, directory: {literal(directory)}, unit: {literal(unit)}",arg)

def array(name,width,items):
    return f"\tvar {name}: FixedArray[u{width},{len(items)}]=fixed_new()\n"+''.join(
        f"\t{name}[{i}]={x}\n" for i,x in enumerate(items))

def build_cases(data):
    build=data["build"]
    for i,(c,answer) in enumerate(build["configs"]):
        strings=[c[k] for k in ("domain","channel","origin","root_text","target")]
        strings+=[c["embedded_bundle_id"] or ""]+c["grants"]+c["linked_capabilities"]
        cuts=[]
        raw=b''
        for value in strings:
            raw+=value.encode()
            cuts.append(len(raw))
        nums=[c[k] for k in ("root_version","targets_seq_floor","time_floor","runtime_abi","plan_format","schema_version")]
        nums+=[c["min_schema_version"] if c["min_schema_version"] is not None else 1<<32,int(c["embedded_bundle_id"] is not None),len(c["grants"])]
        case=output(f"canonical_{i}",f"at_distribution_canonical(data: {literal(raw)}, cuts: cuts.as_slice(), nums: nums.as_slice()",answer)
        yield case.replace("\tvar dst:",array("cuts",32,cuts)+array("nums",64,nums)+"\tvar dst:")
    for i,(n,detail,why) in enumerate(build["errors"]):
        yield output(f"reason_{i}",f'at_distribution_error(phase: {7 if n>32768 else 3}, path: b"app/delivery.json", detail: {literal(detail)}, target: b"", length: {n}',why)
    for i,(phase,path,detail,target,answer) in enumerate([
        (2,"a","denied","","read a: denied; supply a readable delivery.json"),
        (5,"file","gone","","read file: gone"),
        (17,"","","","the archive path is not UTF-8"),
        (19,"auth","bad","mac","exact-apple-auth build failed for mac: bad"),
        (20,"delivery","","","Cargo did not report the exact-apple-delivery archive")]):
        yield output(f"failure_{i}",f'at_distribution_error(phase: {phase}, path: {literal(path)}, detail: {literal(detail)}, target: {literal(target)}, length: 0',answer)
    for bit,files in build["stages"]:
        origin=bool(bit&2)
        args=f'enabled: {flag(bit&1)}, carrier: {flag(bit&4)}, launch: false, name: {literal("origin.plan" if origin else "hello.plan")}, plan: {literal("envelope" if origin else files["hello.plan"])}, ibc: {literal(files.get("app.ibc",""))}, exls: b""'
        yield output(f"staged_{bit}",f"at_delivery_record({args}",files.get("delivery-assets.json",""))
    paths={1:'delivery.json',2:'delivery.json',3:'apple/delivery/swift/DeliveryHost.swift',4:'origin.plan',5:'app.ibc',6:'delivery.json',8:'delivery-assets.json',9:'hello.plan',10:'launch.exls',11:'launch.exls',12:'launch.exls',13:'app.ibc',15:'EXACT_HOURLY_PRIVATE_TARGET',16:'EXACT_HOURLY_PRODUCTS'}
    for phase in range(18):
        yield output(f"path_{phase}",f"at_distribution_path(phase: {phase}",paths.get(phase,''))
    yield from jobs()

def jobs():
    starts=["at_delivery_prepare","at_delivery_stage_bundle_assets","at_delivery_write_bundle","at_distribution_begin_record","at_distribution_begin_archive"]
    for kind in range(5):
        for bits in range(32 if kind==1 else 16 if kind==2 else 8 if kind==3 else 4):
            opt=[flag(bits&mask) for mask in (1,2,4,8)]
            steps=[]
            args=""
            if kind==0:
                steps=[1]+([2] if bits&1 else [])
            elif kind==4:
                steps=[15]+([] if bits&1 else [16])+[19]
            else:
                if kind==3:
                    args=f", enabled: {opt[0]}, carrier: {opt[1]}, launch: {opt[2]}"
                else:
                    args=f", enabled: {opt[0]}, origin: {opt[1]}, carrier: {opt[2]}, launch: {opt[3]}"
                    if bits&4: steps.append(5)
                if bits&1: steps.extend([6,8])
                if kind==1:
                    steps+=[9]+([10] if bits&8 else [11,12] if bits&16 else [11])
                    if bits&4: steps+=[13]
            yield f"""
pub fn test_steps_{kind}_{bits}() -> bool:
	var j: FixedArray[u64,20]=fixed_new()
	j[0]=87
	j[7]=123
	if {starts[kind]}(edit j: j.as_mut_slice(){args})!=0: return false
	return at_distribution_trace(edit j: j.as_mut_slice(), steps: {literal(steps)}, kind: {kind}, bits: {bits})
"""
    yield open("oracle/jobs.lsrk").read()

def count_tests(tests):
    return sum(s.count("pub fn test_") for s in tests)

def replay(rows):
    for i,(enabled,name,plan,ibc,exls,answer) in enumerate(rows):
        args = f'enabled: {flag(enabled)}, carrier: {flag(ibc!=None)}, launch: {flag(exls!=None)}, name: {literal(name)}, plan: {literal(plan)}, ibc: {literal(ibc)}, exls: {literal(exls)}'
        n = len(answer)
        yield f"""
pub fn test_assets_{i}() -> bool:
	var dst: FixedArray[u8,{max(n,1)}]=fixed_new()
	let size=at_delivery_record({args}, edit dst: dst.as_mut_slice())
	if size!={n}: return false
	return dst.as_slice().eq_at(0,{literal(answer)})
"""
        if n:
            yield f"""
pub fn test_credit_{i}() -> bool:
	var dst: FixedArray[u8,{n-1}]=fixed_new()
	dst[0]=99
	let size=at_delivery_record({args}, edit dst: dst.as_mut_slice())
	return size==-{n} and dst[0]==99
"""

