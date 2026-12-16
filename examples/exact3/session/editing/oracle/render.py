"""Feed stock fixture bytes and filesystem replies into the K writer."""
import json
from pathlib import Path


def lit(s):
    if isinstance(s,str):
        s=s.encode()
    return 'b"'+''.join(f'\\x{x:02x}' for x in s or [])+'"'


def b(value):
    return str(bool(value)).lower()


def replay():
    s=Path("oracle/replay.lsrk").read_text()+"\n"+Path("oracle/restore.lsrk").read_text()
    for i,raw in enumerate(Path("oracle/vectors.jsonl").read_text().rstrip("\n").split("\n")):
        row=json.loads(raw)
        if row[0]=="check":
            _,text,name,prop,value,host,result=row
            failed={"location":1,"entry":2,"compile":3,"ok":0}[result[0]]
            ops={1:[1,5],2:[1,2,5],3:[1,2,3,4,5],0:[1,2,3,6]}[failed]
            s+=f"""
pub fn test_ses_edit_preflight_{i}() -> bool:
"""
            step=0
            for op in ops:
                error=failed!=0 and step>=failed
                s+=f"\tif ses_edit_preflight(previous: {step},failed: {b(error)})!={op}: return false\n"
                step=op
            s+="\treturn true\n"
            continue
        if row[0]=="dispatch":
            _,mode,after,staged,result=row
            fresh=mode!=2
            design=fresh and staged is not None
            if result[0]=="ok":
                assert result[1]==("app.contract" if mode==0 else "other.contract")
                assert dict(result[2])["app.contract"]==after
                if staged is not None:
                    assert dict(result[2])["app.forma"]==staged
            failed=result[0]=="error"
            ops=([1] if fresh else [])+([2] if design else [])+[4294967299,5 if failed else 4]
            s+=f"""
pub fn test_ses_edit_dispatch_{i}() -> bool:
"""
            step=0
            for op in ops:
                error=step==3 and failed
                s+=f"\tif ses_edit_dispatch(fresh: {b(fresh)},design: {b(design)},previous: {step},failed: {b(error)},errors: {int(error)})!={op}: return false\n"
                step=op&0xffffffff
            s+="\treturn true\n"
            continue
        if row[0]=="compile_range":
            _,path,file,after,original,line,col,end_col,result=row
            if result is not None:
                assert result[0]==file
            check="not found" if result is None else "found and "+" and ".join(
                f"position[{slot}]=={val}" for slot,val in enumerate(result[1:]))
            s+=f"""
pub fn test_ses_edit_range_{i}() -> bool:
	var position: FixedArray[u64,4]=fixed_new()
	let found=ses_edit_compile_range(path: {lit(path)},file: {lit(file)},after: {lit(after)},source: {lit(original)},known: {b(original is not None)},present: {b(original is not None)},line: {line},col: {col},end_col: {end_col},edit position: position.as_mut_slice())
	return {check}
"""
            continue
        if row[0]=="restore":
            _,design,name,value=row
            s+=f"""
pub fn test_ses_edit_restore_{i}() -> bool:
	return ses_edit_test_restore(design: {lit(design)},name: {lit(name)},wanted: {lit(value)},found: {b(value is not None)})
"""
            continue
        if row[0]=="css":
            _,name,value,bits,operations,expected=row
            pack=lambda seq: b"".join(int(x).to_bytes(4,"little") for x in seq)
            replies=b""
            for start,end,bit,effective,status in operations:
                text=effective.encode()
                replies+=pack([start,end,bit,status,len(text)])+text
            s+=f"""
pub fn test_ses_edit_css_{i}() -> bool:
	return ses_edit_test_css(value: {lit(value)},bits: {lit(pack(bits))},replies: {lit(replies)},expected: {b(expected)})
"""
            continue
        if row[0]=="locate":
            _,info,out=row
            tag,text,id,prop,value,place,call,expect,revision,current,version,mapped,physical,resolution,projection=info
            pack=lambda seq: lit(b"".join(int(x).to_bytes(4,"little") for x in seq))
            if projection:
                nodes,attrs,names,head=projection
                assert out[0]==1
                s+=f"""
pub fn test_ses_edit_graph_admit_{i}() -> bool:
	return ses_edit_test_admit(nodes: {pack(nodes)},attrs: {pack(attrs)},names: {lit(names)},head: {pack(head)},property: {lit(prop)},action: {10 if tag=="written" else 11})
"""
            # Parser and compiler failures occur in the graph provider before
            # any authored file is loaned. Their full errors are compared by
            # the live adapter. Duplicate admission is covered by choice.
            if tag in ("parse","invalid","duplicate"):
                assert out[0]==2
                continue
            if tag=="computed":
                assert out[0]==2 and text[slice(*out[3])]=="Badge(label=currentId)"
                s+=f"""
pub fn test_ses_edit_graph_computed_{i}() -> bool:
	return ses_edit_graph_argument(id: {lit(id)},name: b"label",expected: {lit(out[1])})
"""
                continue
            note=""
            if out[0]==1:
                code=12 if out[8] is not None else (9 if place else 13)
            elif out[2]=="session.expectation":
                code=9
            else:
                note=out[1]
                if "changed since the selection" in note:
                    code=-1
                elif "selected range" in note:
                    code=-8
                elif "selected caller" in note:
                    code=-5
                else:
                    assert "selected declaration" in note
                    code=-6
            def spans(a):
                return a[1:] if a else [0,0]
            fields=[bool(place),bool(mapped),bool(call),revision is not None,0,tag=="implicit",0,0,bool(resolution)]
            fields+=spans(place)+spans(mapped)+spans(call)+spans(physical)
            s+=f"""
pub fn test_ses_edit_graph_location_{i}() -> bool:
	return ses_edit_location_case(input: {pack(fields)},held: {lit(place[0] if place else "")},caller: {lit(call[0] if call else "")},revision: {lit(revision)},current: {lit(current)},version: {lit(version)},note: {lit(note)},expected: {code})
"""
            continue
        if row[0]=="remove":
            _,nodes,head,attrs,names,prop,answer,_=row
            pack=lambda seq: lit(b"".join(x.to_bytes(4,"little") for x in seq))
            code=0 if answer is None else (answer[0]<<32)|answer[1]
            s+=f"""
pub fn test_ses_edit_remove_{i}() -> bool:
	return ses_edit_remove_case(nodes: {pack(nodes)},head: {pack(head)},attrs: {pack(attrs)},names: {lit(names)},property: {lit(prop)},expected: {code})
"""
            continue
        if row[0]=="record_at":
            _,text,nodes,start,slot,span,_,_,_,out=row
            assert bool(slot)==("Ok" in out)
            pack=lambda seq: lit(b"".join(x.to_bytes(4,"little") for x in seq))
            s+=f"""
pub fn test_ses_edit_record_at_{i}() -> bool:
	return ses_edit_test_record_at(text: {lit(text)},nodes: {pack(nodes)},expected: {pack(span or [])},message: {lit(out.get("Err"))},start: {start},slot: {slot})
"""
            continue
        if row[0]=="record_parse":
            _,_,reason,expected,out=row
            assert out["Err"]==expected
            s+=f"""
pub fn test_ses_edit_record_parse_{i}() -> bool:
	return ses_edit_test_record_note(moved: false,reason: {lit(reason)},expected: {lit(expected)})
"""
            continue
        if row[0]=="record_choice":
            _,_,_,kinds,result,_,_,out=row
            if "Ok" in result:
                assert "Ok" in out
                code=1
            else:
                assert result==out
                code=-1 if "ambiguous" in result["Err"] else 0
            s+=f"""
pub fn test_ses_edit_record_choice_{i}() -> bool:
	return ses_edit_test_record_choice(kinds: {lit(kinds)},expected: {code})
"""
            continue
        if row[0]=="site_refs":
            _,index,packet,refs=row
            assert len(refs)==8
            match=" and ".join(f"slots[{i}]=={ref}" for i,ref in enumerate(refs))
            s+=f"""
pub fn test_ses_edit_site_refs_{index}() -> bool:
	var slots: FixedArray[u32,8]=fixed_new()
	if not ses_edit_site_refs(packet: {lit(packet)},edit refs: slots.as_mut_slice()): return false
	return {match}
"""
            continue
        if row[0]=="site":
            _,index,fields,failed,error,label,(success,text,detail)=row
            pack=lambda seq: lit(b"".join(int(x).to_bytes(4,"little") for x in seq))
            s+=f"""
pub fn test_ses_edit_site_{index}() -> bool:
	return ses_edit_site_case(row: {pack(fields)},failed: {failed},error: {lit(error)},label: {lit(label)},success: {b(success)},expected: {lit(text)},detail: {pack(detail) if success else lit(detail)})
"""
            continue
        if row[0]=="held":
            _,tag,reason=row
            s+=f"""
pub fn test_ses_edit_held_{i}() -> bool:
	return ses_edit_held_case(tag: {tag},expected: {lit(reason)})
"""
            continue
        if row[0]=="notice":
            _,tag,message,code,text,ranged,loss,title,argv=row
            fields=[text,code,loss,title,*argv]
            data="".join(fields).encode()
            ends=[len("".join(fields[:j+1]).encode()) for j in range(len(fields))]
            offsets=b"".join(v.to_bytes(4,"little") for v in ends)
            s+=f"""
pub fn test_ses_edit_notice_{i}() -> bool:
	return ses_edit_notice_case(tag: {tag},text: {lit(message)},expected: {lit(data)},ends: {lit(offsets)},ranged: {b(ranged)},argc: {len(argv)})
"""
            continue
        if row[0]=="proof":
            _,original,text,a,z,literal,parsed,span,prior,equal,same,valid=row
            first,end=span or (0,0)
            s+=f"""
pub fn test_ses_edit_proof_{i}() -> bool:
	return ses_edit_proof_case(original: {lit(original)},text: {lit(text)},literal: {lit(literal)},a: {a},b: {z},setting: {b(literal is not None)},parsed: {b(parsed)},present: {b(span is not None)},prior: {b(prior)},equal: {b(equal)},first: {first},end: {end},same: {b(same)},valid: {b(valid)})
"""
            continue
        if row[0]=="relative":
            _,entry,path,expected=row
            s+=f"""
pub fn test_ses_edit_relative_{i}() -> bool:
	return ses_edit_relative_case(entry: {lit(entry)},path: {lit(path)},expected: {lit(expected)},found: {b(expected is not None)})
"""
            continue
        if row[0]=="place":
            _,entry,path,before,after,first,end,file,lo,hi,was,reason=row
            assert (lo,hi)==(first,end)
            s+=f"""
pub fn test_ses_edit_place_{i}() -> bool:
	return ses_edit_place_case(entry: {lit(entry)},path: {lit(path)},before: {lit(before)},after: {lit(after)},first: {first},end: {end},file: {lit(file)},was: {lit(was)},reason: {lit(reason)},self_file: {b(reason is None)})
"""
            continue
        if row[0]=="overlay":
            _,entry,path,after,held,mapped,(actual,reply)=row
            assert actual==entry
            names=bytearray()
            spans=[]
            for key,_ in held:
                raw=key.encode()
                spans.extend([len(names),len(raw)])
                names.extend(raw)
            pairs=[]
            for site in reply:
                if site==[path,after]:
                    pairs.extend([2,1])
                else:
                    idx=held.index(site)
                    pairs.extend([idx+3,idx+2])
            def words(items):
                return lit(b"".join(x.to_bytes(4,"little") for x in items))
            s+=f"""
pub fn test_ses_edit_overlay_{i}() -> bool:
	return ses_edit_overlay_case(path: {lit(path)},names: {lit(names)},data: {words(spans)},expected: {words(pairs)},mapped: {b(mapped)})
"""
            continue
        if row[0]=="retain":
            _,name,flags,kept=row
            s+=f"""
pub fn test_ses_edit_graph_retain_{i}() -> bool:
	var kept: FixedArray[u32,{max(1,len(flags))}]=fixed_new()
	if ses_edit_retain(excluded: {lit(bytes(flags))},edit kept: kept.as_mut_slice().take_mut({len(kept)}))!={len(kept)}: return false
"""
            for at,slot in enumerate(kept):
                s+=f"\tif kept[{at}]!={slot}: return false\n"
            s+="\treturn true\n"
            continue
        if row[0]=="exclude":
            _,p,raw,derives,slots,text,cases=row
            def words(items):
                return b"".join(int(x).to_bytes(4,"little") for x in items)
            tape=bytearray()
            for sites,answers,key,result in cases:
                name=key.encode()
                tape+=words([len(name),len(answers)])+bytes([result])+name+words(sites)
                start=len(tape)+8*len(answers)+4
                values=bytearray()
                for value in answers:
                    data=(value or "").encode()
                    tape+=words([0xffffffff if value is None else start+len(values),len(data)])
                    values+=data
                tape+=words([start+len(values)])+values
            s+=f"""
pub fn test_ses_edit_exclusion_{i}() -> bool:
	return ses_edit_exclusion_case(plan: {lit(words(p))},bytes: {lit(raw)},aliases: {lit(words(derives))},slots: {lit(words(slots))},text: {lit(text)},cases: {lit(tape)})
"""
            continue
        if row[0]=="styles":
            _,theme,cases=row
            tape=bytearray()
            for bit,text,result in cases:
                raw=text.encode()
                tape+=bit.to_bytes(4,"little")+len(raw).to_bytes(4,"little")+bytes([result])+raw
            s+=f"""
pub fn test_ses_edit_style_{i}() -> bool:
	return ses_edit_style_case(theme: {lit(theme)},cases: {lit(tape)})
"""
            continue
        if row[0]=="bound":
            _,p,raw,derives,theme,sites,fields,origins,names,key,written,got,moved,absent=row
            def words(items):
                return b"".join(int(x).to_bytes(4,"little") for x in items)
            s+=f"""
pub fn test_ses_edit_bound_{i}() -> bool:
	return ses_edit_bound_case(plan: {lit(words(p))},bytes: {lit(raw)},aliases: {lit(words(derives))},theme: {lit(theme)},selected: {lit(words(sites))},attrs: {lit(words(fields))},spans: {lit(words(origins))},names: {lit(names)},property: {lit(key)},written: {lit(written)},accepted: {b(got)},moved: {b(moved)},absent: {b(absent)})
"""
            continue
        if row[0]=="targets":
            _,p,raw,derives,nodes,authored,expr,replies,cases=row
            def words(items):
                return b"".join(int(x).to_bytes(4,"little") for x in items)
            if cases[0][0]=="badge-0":
                s+=f"""
pub fn test_ses_edit_candidates_loans_{i}() -> bool:
	return ses_edit_test_loans(plan: {lit(words(p))},bytes: {lit(raw)},sites: {lit(words(nodes))},authored: {lit(words(authored))},expr: {lit(expr)})
"""
            answers=bytearray()
            for node,call,static,keys,data in replies:
                name=(static or "").encode()
                answers+=words([node,call])+bytes([static is not None])+words([len(name),len(keys)*4,len(data)])+name+words(keys)+bytes(data)
            for j,(key,expected) in enumerate(cases):
                buckets=[bytearray(),bytearray()]
                for kind,node,call,arg,alias in expected:
                    encoded=(alias or "").encode()
                    buckets[kind-1]+=words([node,call,arg])+bytes([alias is not None])+words([len(encoded)])+encoded
                want=words([len(buckets[0])+4])+buckets[0]+buckets[1]
                s+=f"""
pub fn test_ses_edit_candidates_{i}_{j}() -> bool:
	return ses_edit_test_candidates(plan: {lit(words(p))},bytes: {lit(raw)},aliases: {lit(words(derives))},sites: {lit(words(nodes))},authored: {lit(words(authored))},expr: {lit(expr)},replies: {lit(answers)},id: {lit(key)},expected: {lit(want)})
"""
            continue
        if row[0]=="before":
            _,text,count,staged,answer=row
            design=staged is not None
            if not answer[0]:
                assert "has no value" in answer[1]
            s+=f"""
pub fn test_ses_edit_before_{i}() -> bool:
"""
            sent=previous=0
            for op in [1]*count+([2] if design else [])+[3,4 if answer[0] else 5]:
                code=op+(sent<<32 if op==1 else 0)
                s+=f"\tif ses_edit_before(count: {count},sent: {sent},previous: {previous},design: {b(design)},failed: {b(op==5)})!={code}: return false\n"
                previous=op
                sent+=op==1
            s+="\treturn true\n"
            continue
        if row[0]=="timing":
            _,kind,enabled,ok,size,rows=row
            assert len(rows)<=1
            if rows:
                stage,obj=rows[0]
                work=json.dumps(obj,sort_keys=True,separators=(",",":"))
            else:
                stage=work=""
            ans=(len(stage)<<32)+len(work)
            s+=f"""
pub fn test_ses_edit_timing_{i}() -> bool:
	var name: FixedArray[u8,32]=fixed_new()
	var work: FixedArray[u8,64]=fixed_new()
	if ses_edit_timing(kind: {kind},start: true,enabled: {b(enabled)},accepted: false,size: 0,edit stage: name.as_mut_slice(),edit work: work.as_mut_slice())!={int(enabled)}: return false
	if ses_edit_timing(kind: {kind},start: false,enabled: {b(enabled)},accepted: {b(ok)},size: {size},edit stage: name.as_mut_slice(),edit work: work.as_mut_slice())!={ans}: return false
	if ses_edit_timing(kind: {kind},start: false,enabled: {b(enabled)},accepted: {b(ok)},size: {size},edit stage: name.as_mut_slice().take_mut({len(stage)}),edit work: work.as_mut_slice().take_mut({len(work)}))!={ans}: return false
	return name.as_slice().eq_at(0,{lit(stage)}) and work.as_slice().eq_at(0,{lit(work)})
"""
            continue
        if row[0] in ("structure","compare"):
            _,left,a,right,d,expected=row
            words=lambda seq:lit(b"".join(x.to_bytes(8,"little") for x in seq))
            assert max(len(left),len(right))<=512
            s+=f"""
pub fn test_ses_edit_structure_{i}() -> bool:
	return ses_edit_test_structure(l: {words(left)},a: {lit(a)},r: {words(right)},b: {lit(d)})=={b(expected)}
"""
            continue
        if row[0]=="publish":
            _,before,after,start,stop,at,replacement,place=row
            arg=replacement is not None
            if arg:
                lo=start
                hi=start+len(replacement.encode())
                assert after.encode()[lo:hi]==replacement.encode() and place is None
            else:
                _,lo,hi=place
            head,extent=at or ([],[])
            s+=f"""
pub fn test_ses_edit_publish_{i}() -> bool:
	var head: FixedArray[u32,4]=fixed_new()
	var extent: FixedArray[u32,4]=fixed_new()
	var result: FixedArray[u32,2]=fixed_new()
"""
            for key,seq in [("head",head),("extent",extent)]:
                for j,num in enumerate(seq or []):
                    s+=f"\t{key}[{j}]={num}\n"
            s+=f"""
	if not ses_edit_publish(before: {lit(before)},after: {lit(after)},start: {start},stop: {stop},argument: {b(arg)},head: head.as_slice().take({len(head)}),extent: extent.as_slice().take({len(extent or [])}),edit result: result.as_mut_slice()): return false
	return result[0]=={lo} and result[1]=={hi}
"""
            continue
        if row[0]=="open":
            _,app,root,error,keys,result=row
            s+=f"""
pub fn test_ses_edit_open_{i}() -> bool:
	var job: FixedArray[u32,2]=fixed_new()
	var dst: FixedArray[u8,256]=fixed_new()
"""
            def request(raw,resolved,reason,ok,op,slot,want):
                call=f"ses_edit_open(count: {len(keys)},raw: {lit(raw)},resolved: {lit(resolved)},reason: {lit(reason)},ok: {b(ok)},edit job: job.as_mut_slice(),edit dst: dst.as_mut_slice())"
                size=len(want.encode() if isinstance(want,str) else want)
                return f"\tif {call}!={size}: return false\n\tif job[0]!={op} or job[1]!={slot} or not dst.as_slice().eq_at(0,{lit(want)}): return false\n"
            s+=request(None,None,None,True,1,0,[])
            if root is None:
                s+=request(app,None,error,False,5,0,result[1])
            else:
                entry=result[1] if result[0] else root+list(b"/app.contract")
                s+=request(app,root,None,True,2 if keys else 3,0,entry)
                for slot,(raw,resolved) in enumerate(keys,1):
                    s+=request(raw,resolved,None,resolved is not None,3 if slot==len(keys) else 2,slot,result[2][slot-1])
                s+=request(None,None,None,result[0],4 if result[0] else 6,len(keys),[])
            s+="\treturn true\n"
            continue
        if row[0]=="outside":
            _,file,name,line,col,msg=row
            s+=f"""
pub fn test_ses_edit_graph_outside_{i}() -> bool:
	var dst: FixedArray[u8,256]=fixed_new()
	let expected={lit(msg)}
	let n=ses_edit_location_text(code: -9,file: {lit(file)},id: {lit(name)},detail: b"",argument: false,first: {line},end: {col},edit dst: dst.as_mut_slice().take_mut(expected.len))
	return n==as_i64(expected.len) and dst.as_slice().eq_at(0,expected)
"""
            continue
        if row[0]=="files":
            _,keys,observed=row
            names=bytearray()
            spans=bytearray()
            for at,key in enumerate(keys):
                for value in (len(names),len(key),len(str(at))):
                    spans.extend(value.to_bytes(4,"little"))
                names.extend(key)
            s+=f"""
pub fn test_ses_edit_files_{i}() -> bool:
	var data: FixedArray[u32,36]=fixed_new()
	var dst: FixedArray[u32,36]=fixed_new()
	let packed={lit(spans)}
	for i in 0..<packed.len/4: data[i]=packed.read_u32_le(i*4)
	if ses_edit_files(data: data.as_slice().take(packed.len/4),paths: {lit(names)},edit dst: dst.as_mut_slice().take_mut(packed.len/4))!={len(observed)//2}: return false
"""
            for at,value in enumerate(observed):
                s+=f"\tif dst[{len(keys)+at}]!={value}: return false\n"
            s+="\treturn true\n"
            continue
        if row[0]=="rank":
            _,keys,query,rank=row
            names=bytearray()
            spans=bytearray()
            for key in keys:
                spans.extend(len(names).to_bytes(4,"little")+len(key).to_bytes(4,"little"))
                names.extend(key)
            s+=f"""
pub fn test_ses_edit_rank_{i}() -> bool:
	var keys: FixedArray[u32,64]=fixed_new()
	let packed={lit(spans)}
	for i in 0..<packed.len/4: keys[i]=packed.read_u32_le(i*4)
	return ses_edit_rank(keys: keys.as_slice().take(packed.len/4),bytes: {lit(names)},key: {lit(query)})=={0 if rank is None else rank+1}
"""
            continue
        if row[0]=="walk":
            _,text,moved,members,roots,edges,order=row
            pack=lambda seq:b"".join(x.to_bytes(4,"little") for x in seq)
            assert len(edges)==2*len(order) and len(order)<=256
            s+=f"""
pub fn test_ses_edit_walk_{i}() -> bool:
	return ses_edit_test_walk(members: {members},roots: {roots},edges: {lit(pack(edges))},wanted: {lit(pack(order))})
"""
            continue
        if row[0]=="mounted_site":
            _,source,root,path,resolved,mapped,called,named,bound,message,diagnostic=row
            assert diagnostic=="session.no-target"
            s+=f"""
pub fn test_ses_edit_mounted_site_{i}() -> bool:
	var dst: FixedArray[u8,128]=fixed_new()
	let reason=ses_edit_mounted_site(root: {lit(root)},path: {lit(path)},resolved: {b(resolved)},mapped: {b(mapped)},called: {b(called)},named: {b(named)},bound: {b(bound)})
	let count=ses_edit_argument_error(reason:,property: b"opacity",prop: b"",edit dst: dst.as_mut_slice())
	return count=={len(message.encode())} and dst.as_slice().eq_at(0,{lit(message)})
"""
            continue
        if row[0]=="mounted_range":
            _,source,line,col,last,stop,start,end,ln,column=row
            s+=f"""
pub fn test_ses_edit_mounted_range_{i}() -> bool:
	var position: FixedArray[u64,4]=fixed_new()
	if not ses_edit_argument_range(text: {lit(source)},line: {line},col: {col},last: {last},stop: {stop},edit position: position.as_mut_slice()): return false
	return position[0]=={start} and position[1]=={end} and position[2]=={ln} and position[3]=={column}

pub fn test_ses_edit_spelling_location_{i}() -> bool:
	var place: FixedArray[u64,4]=fixed_new()
	var dst: FixedArray[u8,512]=fixed_new()
	if ses_edit_expectation(file: b"app.contract",text: {lit(source)},first: {start},end: {end},edit position: place.as_mut_slice(),edit dst: dst.as_mut_slice())<=0: return false
	return place[0]=={start} and place[1]=={end} and place[2]=={ln} and place[3]=={column}
"""
            continue
        if row[0]=="arg":
            (_,source,property,change,expect,p,raw,node,call,line,col,attrs,keys,which,fields,
             origins,names,written,args,labels,texts,theme,value,cuts,outcome)=row
            def words(items):
                return b"".join(int(x).to_bytes(4,"little") for x in items)
            start=end=0
            status=outcome[0]
            after=diff=reason=""
            if status==1:
                _,after,changes,_,_,start,end=outcome
                diff="".join(s+chr(10) for s in changes)
            if status==2:
                _,reason,kind,span=outcome
                if reason.startswith("The present spelling"):
                    start,end=span
                    status=3
                elif "does not read one" in reason:
                    status=4
                elif "supplied by" in reason:
                    status=5
                else:
                    assert "computed" in reason,reason
                    status=6
            info=words([len(args)*4,len(labels)])+words(args)+bytes(labels)
            start_text=len(info)+len(texts)*16
            data=bytearray()
            for item,cut in zip(texts,cuts,strict=True):
                x,y=cut or (0,0)
                data_item=item.encode()
                info+=words([x,y,start_text+len(data),len(data_item)])
                data+=data_item
            info+=data
            s+=f"""
pub fn test_ses_edit_arg_{i}() -> bool:
	return ses_edit_arg_case(source: {lit(source)},property: {lit(property)},plan: {lit(words(p))},bytes: {lit(raw)},node: {node},call: {call},line: {line},col: {col},ordinal: {which or 0},attrs: {lit(words(attrs))},attr_names: {lit(keys)},fields: {lit(words(fields))},origins: {lit(words(origins))},names: {lit(names)},written: {lit(written)},info: {lit(info)},theme: {lit(theme)},value: {lit(value)},after: {lit(after)},diff: {lit(diff)},reason: {lit(reason)},status: {status},start: {start},end: {end},setting: {b(change is not None)},required: {b(expect is not None)},expected: {lit(expect)})
"""
            continue
        if row[0]=="format":
            _,prop,value,bits,css,typed,token=row
            words=b"".join(int(x).to_bytes(4,"little") for x in bits)
            s+=f"""
pub fn test_ses_edit_format_{i}() -> bool:
	return ses_edit_value_token(property: {lit(prop)},value: {lit(value)},bits: {lit(words)},token: {lit(token)},css: {b(css)},typed: {b(typed)})
"""
            continue
        if row[0]=="apply":
            _,text,prop,token,expect,head,nodes,index,rows,names,selected,tag,spans,outcome=row
            def pack(items):
                return lit(b"".join(int(x).to_bytes(4,"little") for x in items))
            start=end=0
            status=outcome[0]
            after=diff=reason=""
            point=[]
            if status==1:
                _,after,changes,point,start,end=outcome
                diff="".join(line+chr(10) for line in changes)
            else:
                _,reason,kind,span=outcome
                if reason.startswith("The present spelling"):
                    start,end=span
                    status=8
            s+=f"""
pub fn test_ses_edit_apply_{i}() -> bool:
	return ses_edit_apply_case(text: {lit(text)},property: {lit(prop)},token: {lit(token)},expect: {lit(expect)},position: {pack(head)},all: {pack(nodes)},rows: {pack(rows)},names: {lit(names)},spans: {pack(spans)},at: {pack(point)},after: {lit(after)},diff: {lit(diff)},reason: {lit(reason)},index: {index},selected: {selected or 0},tag: {tag},status: {status},first: {start},end: {end},setting: {b(token is not None)},required: {b(expect is not None)})
"""
            continue
        if row[0]=="domain":
            _,label,variant,slots,writes,states,strings,derives,text,pool,domain,answers=row
            def words(items):
                return b"".join(int(x).to_bytes(4,"little") for x in items)
            rows=bytearray()
            for slot,items in domain.items():
                rows.extend(words((slot,0xffffffff)))
                for item in items:
                    raw=item.encode()
                    rows.extend(words((slot,len(raw)))+raw)
            tests=bytearray()
            for op,arg,name,id,wanted in answers:
                raw=name.encode()
                key=id.encode()
                tests.extend(words((op,arg,len(raw),len(key)))+bytes([wanted])+raw+key)
            s+=f"""
pub fn test_ses_edit_domain_{i}() -> bool:
	return ses_edit_domain_case(slots: {lit(words(slots))},writes: {lit(words(writes))},states: {lit(words(states))},strings: {lit(words(strings))},derives: {lit(words(derives))},text: {lit(text)},pool: {lit(pool)},expected: {lit(rows)},queries: {lit(tests)})
"""
            continue
        if row[0]=="value":
            _,rows,pool,body,answer=row
            data=lit(b"".join(v.to_bytes(4,"little") for v in rows))
            expected=lit(b"".join(v.to_bytes(8,"little") for v in answer or []))
            s+=f"""
pub fn test_ses_edit_value_{i}() -> bool:
	return ses_edit_value_case(rows: {data},pool: {lit(pool)},body: {lit(body)},expected: {expected})
"""
            continue
        if row[0]=="mapped":
            _,rows,text,path,line,col,answer=row
            data=lit(b"".join(v.to_bytes(4,"little") for v in rows))
            expected=lit(b"".join(v.to_bytes(4,"little") for v in answer))
            s+=f"""
pub fn test_ses_edit_mapped_{i}() -> bool:
	return ses_edit_mapped_case(rows: {data},text: {lit(text)},path: {lit(path)},line: {line},col: {col},expected: {expected})
"""
            continue
        if row[0]=="single":
            _,code,answer=row
            expected=lit(b"".join(v.to_bytes(8,"little") for v in answer or []))
            s+=f"""
pub fn test_ses_edit_instruction_{i}() -> bool:
	return ses_edit_instruction_case(code: {lit(code)},expected: {expected})
"""
            continue
        if row[0]=="numeric":
            _,tag,child,result=row
            s+=f"""
pub fn test_ses_edit_numeric_{i}() -> bool:
	return ses_edit_numeric(tag: {tag},child: {child})=={b(result)}
"""
            continue
        if row[0]=="calls":
            _,n,rows,queries,walk,origins=row
            def words(items):
                return lit(b"".join(x.to_bytes(4,"little") for x in items))
            s+=f"""
pub fn test_ses_edit_index_{i}() -> bool:
	return ses_edit_calls_case(n: {n},rows: {words(rows)},queries: {words(queries)},walk: {words(walk)},origins: {words(origins)})
"""
            continue
        if row[0]=="input":
            _,app,root,host,path,reason,note=row
            s+=f"""
pub fn test_ses_edit_input_{i}() -> bool:
	return ses_edit_input_case(app: {lit(app)},root: {lit(root)},host: {lit(host)},path: {lit(path)},reason: {lit(reason)},captured: {b(host is not None)},note: {lit(note)})
"""
            continue
        if row[0]=="compile":
            _,app,root,host,id,message,file,related,note=row
            rows=b"".join((0xffffffff if p is None else len(p)).to_bytes(4,"little")+bytes(p or []) for p in related)
            s+=f"""
pub fn test_ses_edit_compile_{i}() -> bool:
	return ses_edit_compile_case(app: {lit(app)},root: {lit(root)},host: {lit(host)},id: {lit(id)},message: {lit(message)},file: {lit(file)},related: {lit(rows)},captured: {b(host is not None)},named: {b(file is not None)},note: {lit(note)})
"""
            continue
        if row[0]=="name":
            _,expr,id,kind=row
            s+=f"""
pub fn test_ses_edit_name_{i}() -> bool:
	return ses_edit_may_name(expr: {lit(expr)},id: {lit(id)})=={kind}
"""
            continue
        if row[0]=="choice":
            _,id,kinds,sites,called,accepted,error=row
            names=[site[0] for site in sites]
            picks=[names.index(name)+1 for name in called]
            def encode(site):
                name,line,col=site
                text=name.encode()
                return b"".join(n.to_bytes(4,"little") for n in (line,col,len(text)))+text
            data=b"".join(encode(sites[j-1]) for j in picks)
            found=names.index(accepted)+1 if accepted is not None else 0
            s+=f"""
pub fn test_ses_edit_choice_{i}() -> bool:
	return ses_edit_choice_case(id: {lit(id)},kinds: {lit(kinds)},requests: {lit(picks)},sites: {lit(data)},note: {lit(error)},accepted: {found})
"""
            continue
        if row[0]=="header":
            _,text,line,col,end,source,last,point=row
            s+=f"""
pub fn test_ses_edit_header_{i}() -> bool:
	return ses_edit_header_case(src: {lit(text)},line: {line},col: {col},end_col: {end},source_id: {source},last_line: {last})=={point}
"""
            continue
        if row[0]=="lines":
            _,text,sub,l,c,q,d,a,z,first,lo,hi,lines,after=row
            diff="".join(line+"\n" for line in lines)
            s+=f"""
pub fn test_ses_edit_lines_{i}() -> bool:
	return ses_edit_lines_case(text: {lit(text)},sub: {lit(sub)},l: {l},c: {c},q: {q},d: {d},a: {a},z: {z},first: {first},lo: {lo},hi: {hi},diff: {lit(diff)},after: {lit(after)})
"""
            continue
        _,case,before,after,initial,old,ready,staged,final,tag,error,source,temp,mode,claims=row
        failure,code,detail={
            "missing":(2,1,"No such file or directory (os error 2)"),
            "directory":(2,3,""),"symlink":(2,3,""),"held":(6,2,error),
            "vanished":(15,1,"No such file or directory (os error 2)"),
            "rename":(16,1,"No such file or directory (os error 2)"),
            "cannot_unlink":(7,2,"Is a directory (os error 21)"),
        }.get(case,(0,0,""))
        assert claims==int(case=="held")
        assert mode in (None,0o640)
        assert temp==(old if case=="held" else None)
        assert bytes(staged or [])==(
            after.encode() if ready else bytes(temp or []))
        s+=f"""
pub fn test_ses_edit_stage_{i}() -> bool:
	return ses_edit_trace(before: {lit(before)}, after: {lit(after)}, initial: {lit(initial)}, final: {lit(final)}, old: {b(old is not None)}, cancel: {b(case=="drop")}, failure: {failure}, code: {code}, detail: {lit(detail)}, ready: {b(ready)}, tag: {tag}, error: {lit(error)}, result: {lit(source)}, held: {b(claims)})
"""
    return s
