def boolean(x): return "true" if x else "false"
def literal(b):
    if isinstance(b,str): b=b.encode()
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else '\\x%02x'%x for x in b)+'"'

def case(op,args):
    if op=="scenario":
        text,html,destroyed=args
        return f"""var tmp: FixedArray[u8, 256]=fixed_new()
var link: FixedArray[u8, 128]=fixed_new()
if clip_scenario(step: 0, edit dst: buf.as_mut_slice())!=2 or not buf.as_slice().eq_at(0, {literal(text)}): return false
if clip_scenario(step: 1, edit dst: buf.as_mut_slice())!=1: return false
if clip_scenario(step: 2, edit dst: tmp.as_mut_slice())!=3: return false
var n: u32=0
while n<256 and tmp[n]!=0: n+=1
let r=clip_html(s: tmp.as_slice().take(n), edit dst: buf.as_mut_slice(), edit link: link.as_mut_slice())
if r!={len(html)} or not buf.as_slice().eq_at(0, {literal(html)}): return false
return (clip_scenario(step: 3, edit dst: buf.as_mut_slice())==4)=={boolean(destroyed)}"""
    if op=="queue":
        a,b,lease,pending,replace,cancelled,html,left,text=args
        lines=['var ids: FixedArray[u64, 2]=fixed_new()']
        def queue(enq,req,actual,want,gen,now,expect):
            lines.append(f'if clip_queue(edit ids: ids.as_mut_slice(), enqueue: {boolean(enq)}, request: {req}, pending: true, actual: {actual}, expected: {want}, generation: {gen}, current: {now})!={expect}: return false')
        queue(True,a,0,0,1,1,5<<32)
        queue(True,b,0,0,1,1,(5<<32)+1)
        queue(False,b,0,lease,1,1,0)
        lines.append(f'if clip_count(ids.as_slice())!={pending}: return false')
        queue(False,a,lease,lease,1,1+int(replace),(3 if cancelled else 4)<<32)
        queue(False,b,lease+1,lease+1,1+int(replace),1+int(replace),(4<<32)+1)
        lines.append(f'if clip_count(ids.as_slice())!={left}: return false')
        lines.append(case('html',['<b onclick=x>b</b>',html,text]))
        return '\n'.join(lines)
    if op=="edge":
        text,ok,read,html=args
        assert text==read and html is None
        return f"""var edge: FixedArray[u64, 5]=fixed_new()
if clip_admit(op: 2, size: {len(text.encode())}, cap: 67108864, activation: false)!=1: return false
return (clip_edge(edit edge: edge.as_mut_slice(), event: 2)==2)=={boolean(ok)} and edge[1]==2"""
    if op in ("spill","retry"):
        requests=[1,2,3,4,5,6,0]
        lines=['var edge: FixedArray[u64, 5]=fixed_new()']
        def effect(code,completion=0):
            lines.append(f'if clip_spill(edit edge: edge.as_mut_slice(), completion: {completion})!={code}: return false')
        if op=="retry":
            failed,suffix,count=args
            assert failed and count==1
            effect(1);effect(11,2)
            names=[suffix]
        else:
            a,b,expired,destroyed,error=args
            assert expired==destroyed==1 and error=="SESSION_DESTROYED"
            names=[a,b]
        for name in names:
            for req in requests: effect(req)
            expected='exact-clipboard-same-'+name
            lines.append(f'if clip_filename(tag: b"same", seq: edge[2], edit dst: buf.as_mut_slice())!={len(expected)} or not buf.as_slice().eq_at(0, {literal(expected)}): return false')
        lines.append('if clip_edge(edit edge: edge.as_mut_slice(), event: 5)!=5: return false')
        effect(10)
        return '\n'.join(lines+['return true'])
    if op=="initial":
        s=args[0]
        return f'return clip_initial(edit dst: buf.as_mut_slice())=={len(s)} and buf.as_slice().eq_at(0, {literal(s)})'
    if op=="reduce":
        name,text,values,status,clean,plain=args
        steps=['var nums: FixedArray[u64, 512]=fixed_new()', 'var tmp: FixedArray[u8, 512]=fixed_new()', 'var alt: FixedArray[u8, 512]=fixed_new()', 'var sizes: FixedArray[u32, 2]=fixed_new()']
        for i,n in enumerate(values or []): steps.append(f'nums[{i}]={n}')
        steps.append(f'let tag=clip_op({literal(name)})')
        steps.append(f'let action=clip_reduce(op: tag, text: {literal(text)}, array: {boolean(values is not None)}, numbers: nums.as_slice().take({len(values or [])}), edit scratch: tmp.as_mut_slice(), edit clean: buf.as_mut_slice(), edit plain: alt.as_mut_slice(), edit lengths: sizes.as_mut_slice())')
        if status==3:
            steps.append(f'if sizes[0]!={len(clean.encode())} or not buf.as_slice().eq_at(0, {literal(clean)}): return false')
            steps.append(f'if sizes[1]!={len(plain.encode())} or not alt.as_slice().eq_at(0, {literal(plain)}): return false')
        steps.append(f'if action!={status}: return false')
        steps.append('var slots: FixedArray[u64, 5]=fixed_new()')
        steps.append(f'let publish=clip_publish(action: action, request: 37, edit fields: slots.as_mut_slice())')
        if not status: steps.append('return not publish')
        else:
            session,src,markup,result={1:(0,0,0,1),2:(1,1,0,0),3:(1,2,3,2),4:(1,0,0,0),5:(0,0,0,3),6:(0,0,0,4)}[status]
            steps.append(f'return publish and slots[0]==37 and slots[1]=={session} and slots[2]=={src} and slots[3]=={markup} and slots[4]=={result}')
        return '\n'.join(steps)
    if op in ("tracker","path"):
        steps=['var rows: FixedArray[u32, 96]=fixed_new()', 'var keys: FixedArray[u8, 512]=fixed_new()']
        if op=="path": assert len(args)==2 and len(args[0])==len(args[1])
        events=args[0] if op=="tracker" else [(1,0,key,None,state,None) for key,state in zip(*args)]
        for action,time,key,before,after,removed in events:
            snapshot=b''.join(bytes([len(k.encode())])+k.encode() for k in after)
            assert len(key.encode())<32 and len(after)<16
            steps.append(f'if not audit_track(edit rows: rows.as_mut_slice(), edit keys: keys.as_mut_slice(), path: {literal(key)}, op: {action}, time: {time}, expected: {literal(snapshot)}): return false')
        return '\n'.join(steps+['return true'])
    if op=="writer":
        target,grant,opened,results=args
        lines=['var state: FixedArray[u64, 6]=fixed_new()',f'let opened=clip_writer_open(session: 1, generation: 2, tv: {boolean(target=="tvos")}, granted: {boolean(grant)}, edit state: state.as_mut_slice())']
        if not opened: return '\n'.join(lines+['return not opened'])
        lines.append('if not opened: return false')
        for j,x in enumerate(results):
            if j in (0,1,3,6):
                value=literal('' if j==6 else 'diary 🥑')
                lines.append(f'if clip_begin(edit state: state.as_mut_slice(), text: {value}, foreground: {boolean(j!=0)})!={x}: return false')
            else:
                req=results[6] if j==7 else results[1]+int(j==2)
                lines.append(f'if clip_finish(edit state: state.as_mut_slice(), request: {req}, succeeded: {boolean(j!=7)})!={boolean(x)}: return false')
        return '\n'.join(lines+['return clip_close_writer(edit state: state.as_mut_slice())'])
    if op=="code":
        x,s=args
        return f'return clip_code(status: {x}, edit dst: buf.as_mut_slice())=={len(s)} and buf.as_slice().eq_at(0, {literal(s)})'
    if op=="buffer":
        output,input_,size,status,length,null=args
        action=0 if not output else 1 if status==10 else 2
        return f'return clip_buffer(freeing: false, output: {boolean(output)}, input: {boolean(input_)}, size: {size})=={action} and clip_buffer(freeing: true, output: true, input: {boolean(not null)}, size: {length})=={3 if null else 4}'
    if op=="html":
        text,clean,plain=args
        return f"""var link: FixedArray[u8, 4096]=fixed_new()
let size=clip_html(s: {literal(text)}, edit dst: buf.as_mut_slice(), edit link: link.as_mut_slice())
if size!={len(clean.encode())} or not buf.as_slice().eq_at(0, {literal(clean)}): return false
let count=clip_plain(s: {literal(clean)}, edit dst: buf.as_mut_slice())
return count=={len(plain.encode())} and buf.as_slice().eq_at(0, {literal(plain)})"""
    if op=="invalid":
        text,status=args
        return f"""var link: FixedArray[u8, 16]=fixed_new()
return clip_html(s: {literal(text)}, edit dst: buf.as_mut_slice(), edit link: link.as_mut_slice())=={status<<32}"""
    if op=="crc":
        v,expected=args
        return f'return clip_crc({literal(v)})=={expected}'
    if op=="png":
        v,st,detail,out=args
        r=(st<<32)+(detail if st else len(out))
        check=f'let r=clip_png(s: {literal(v)}, edit dst: buf.as_mut_slice())\nreturn r=={r}'
        if not st: check+=f' and buf.as_slice().eq_at(0, {literal(out)})'
        return check
    if op=="limit":
        n=args[0]
        return f'return clip_limit({n}) and not clip_limit({n+1})'
    if op=="schema":
        s=args[0]
        return f'return clip_schema(edit dst: buf.as_mut_slice())=={len(s)} and buf.as_slice().eq_at(0, {literal(s)})'
    if op=="identity":
        return '\n'.join(f'if clip_identity(write: {b}, edit dst: buf.as_mut_slice())!={len(s)} or not buf.as_slice().eq_at(0, {literal(s)}): return false' for b,s in zip(['false','true'],args))+'\nreturn true'
    raise ValueError(op)

def replay(rows):
    for i,(op,*args) in enumerate(rows):
        code=case(op,args)
        if 'buf.' in code: code='var buf: FixedArray[u8, 8192]=fixed_new()\n'+code
        yield f'pub fn test_clip_{op}_{i}() -> bool:\n  facets fuel\n  '+code.replace('\n','\n  ')+'\n'


def check_entry(report, path, source):
    """One complete Update 7 entry must account for every test in the file."""
    import re
    assert report["test_report_version"] == 2 and report["entry_errors"] == 0, path
    entry, = report["entries"]
    assert entry["path"] == path and entry["status"] == "complete", (path, entry["error"])
    expected = re.findall(r"^(?:pub )?fn (test_\w+)\(", source, re.M)
    tests = entry["tests"]
    assert expected and sorted(expected) == sorted(t["name"] for t in tests), path
    for status in ("passed", "failed"):
        assert report[status] == sum(t["status"] == status for t in tests), path
    assert report["passed"] + report["failed"] == len(expected), path
    assert report["ok"] == (report["failed"] == 0), path
