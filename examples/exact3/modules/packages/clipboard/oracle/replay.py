def boolean(x): return "true" if x else "false"
def literal(b):
    if isinstance(b,str): b=b.encode()
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else '\\x%02x'%x for x in b)+'"'

def case(op,args):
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
        steps.append(f'return action=={status}')
        return '\n'.join(steps)
    if op=="tracker":
        steps=['var rows: FixedArray[u64, 16]=fixed_new()']
        for action,time,key,before,after,removed in args[0]:
            keys=b''.join(len(k).to_bytes(4,"little")+k.encode() for k in before)
            if action==1: result=(3 if key in before else 2)<<32|after.index(key)
            elif removed: result=4<<32|before.index(removed[0])
            else: result=0
            steps.append(f'if clip_tracker(edit rows: rows.as_mut_slice(), keys: {literal(keys)}, key: {literal(key)}, op: {action}, time: {time})!={result}: return false')
            steps.append(f'if rows[0]!={len(after)}: return false')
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
