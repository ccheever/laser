import json,struct
from pathlib import Path

def words(data):
    return ''.join('\\x%02x'%v for v in struct.pack('<'+'Q'*len(data),*data))

def scenarios(literal):
    body=['''fn lo_trace_audit_case(raw:Slice[u8], text:Slice[u8], units,current:u32, scan:bool, visits:u64, expected:Slice[u8], count:u32) -> bool:
	facets no_gc, fuel
	var w:FixedArray[u64,1024]=fixed_new()
	var findings:FixedArray[u64,260]=fixed_new()
	var dst:FixedArray[u8,16384]=fixed_new()
	for i in 0..<raw.len/8:
		w[i]=raw.read_u64_le(i*8)
	if not lo_trace_refusals(w:w.as_slice().take(raw.len/8),text:,units:,current:,previous_error:b"",scan:,edit results:findings.as_mut_slice(),edit dst:dst.as_mut_slice()): return false
	if findings[0]!=as_u64(count) or findings[1]!=visits: return false
	var p:u32=0
	for i in 0..<count:
		let msg=findings[i+2]
		let n=as_u32(msg)
		if not expected.eq_at(p,dst.as_slice().tail(as_u32(msg>>32)).take(n)): return false
		if expected[p+n]!=0: return false
		p+=n+1
	return p==expected.len

fn lo_trace_event_case(events:Slice[u8], reserved:bool, slots:u64, has:bool, peak:u64, verbs:Slice[u8]) -> bool:
	facets no_gc, fuel
	var result:FixedArray[u64,64]=fixed_new()
	if not lo_trace_events(events:,reserved:,slots:,edit result:result.as_mut_slice()): return false
	if (result[0]==1)!=has or result[1]!=peak: return false
	var at:u32=0
	for i in 0..<as_u32(result[2]):
		let v=result[3+i]
		let n=as_u32(v)
		if not verbs.eq_at(at,events.tail(as_u32(v>>32)).take(n)): return false
		if verbs[at+n]!=0: return false
		at+=n+1
	return at==verbs.len
''']
    for i,line in enumerate(Path('oracle/audit.jsonl').read_text().splitlines()):
        case=json.loads(line)
        text=bytearray()
        def span(s):
            if s is None:return 2**64-1
            data=s.encode()
            v=(len(text)<<32)|len(data)
            text.extend(data)
            return v
        w=[]
        for key,(command,prep) in case['commands'].items():
            w.extend([span(key),span(command),span(prep),0])
        commands=len(w)//4
        rows=case['rows'] or {'Ok':[]}
        prev=case['previous'] or {'Ok':[]}
        body.extend([f'pub fn test_lo_trace_audit_{i}() -> bool:', '\tfacets no_gc, fuel'])
        change=2 if 'loop/src/hourly/apple-trace.json' in case['changed'] else int(case['counts'][0]!=0)
        paths=[span(v) for v in case['changed']]
        body.append(f'\tvar changed:FixedArray[u64,{len(paths)}]=fixed_new()')
        body.append('\tvar plan:FixedArray[u64,3]=fixed_new()')
        for j,path in enumerate(paths):
            body.append(f'\tchanged[{j}]={path}')
        start=1 if change else 0
        body.append(f'\tif lo_trace_audit_read(event:0,paths:changed.as_slice(),text:{literal(text.decode())},present:false,ok:true,rows:0,edit plan:plan.as_mut_slice())!={start} or plan[0]!={change}: return false')
        if change:
            after=3 if 'Err' in rows else (2 if change==2 else 4)
            n=len(rows.get('Ok',[]))
            ok=str('Ok' in rows).lower()
            present=str(case['rows'] is not None).lower()
            args='paths:changed.as_slice(),text:b""'
            body.append(f'\tif lo_trace_audit_read(event:1,{args},present:{present},ok:{ok},rows:{n},edit plan:plan.as_mut_slice())!={after}: return false')
            body.extend(['\tvar files=plan[1]', '\tvar parsed=plan[2]'])
            if after==2:
                m=len(prev['Ok'])
                body.append(f'\tif lo_trace_audit_read(event:2,{args},present:true,ok:true,rows:{m},edit plan:plan.as_mut_slice())!=4: return false')
                body.extend(['\tfiles+=plan[1]', '\tparsed+=plan[2]'])
            body.append(f'\tif files!={case["counts"][0]} or parsed!={case["counts"][1]}: return false')
        for path in case['changed']:
            if len(case['changed'])==1:
                body.append(f'\tif lo_trace_changed({literal(path)})!={change}: return false')
        if change==0 or 'Err' in rows:
            if 'Err' in rows and change:
                assert rows['Err']==case['answer']['Ok'][0]
                body.append('\treturn test_lo_trace_decode_9()')
            else:
                body.append('\treturn true')
            continue
        for key,command,prep,p,valid in rows['Ok']+prev['Ok']:
            w.extend([span(key),span(command),span(prep),int(p)+2*valid])
        expected=case['answer']['Ok']
        answer=literal(''.join(s+'\0' for s in expected))
        seed=str(case['seed']).lower()
        body.append(f'\treturn lo_trace_audit_case(raw:b"{words(w)}",text:{literal(text.decode())},units:{commands},current:{len(rows["Ok"])},scan:{seed},visits:{case["counts"][2]},expected:{answer},count:{len(expected)})')
    for i,(events,reserved,row) in enumerate(json.loads(Path('oracle/capture.json').read_text())):
        body.extend([f'pub fn test_lo_trace_events_{i}() -> bool:', '\tfacets no_gc, fuel'])
        # Replay the full row returned by Capture::finish. Recompute the
        # compact identity hash from the observed writes and event fields.
        source=literal(json.dumps([row], separators=(',',':')))
        digest=literal(row['recording'])
        body.extend(['\tvar bytes:FixedArray[u8,1024]=fixed_new()',
                     '\tvar result_bytes:FixedArray[u8,512]=fixed_new()',
                     '\tvar fields:FixedArray[u64,128]=fixed_new()',
                     f'\tif lo_trace_parse(s:{source},edit w:fields.as_mut_slice(),edit text:bytes.as_mut_slice(),edit err:result_bytes.as_mut_slice())!=1: return false',
                     '\tvar hash:FixedArray[u8,64]=fixed_new()',
                     '\tif lo_trace_recording(w:fields.as_slice(),text:bytes.as_slice(),edit scratch:result_bytes.as_mut_slice(),edit dst:hash.as_mut_slice())!=64: return false',
                     f'\tif not hash.as_slice().eq_at(0,{digest}): return false'])
        verbs=literal(''.join(v+'\0' for v in row.get('simctl',[])))
        args=str(reserved is not None).lower(),reserved or 0,str('slots' in row).lower(),row.get('slots',0)
        body.append(f'\treturn lo_trace_event_case(events:{literal(events)},reserved:{args[0]},slots:{args[1]},has:{args[2]},peak:{args[3]},verbs:{verbs})')
    return body
