def flag(v):
    return str(bool(v)).lower()


def case(name, body):
    return f'@export_abi\npub fn test_at_sources_{name}() -> bool:\n' + ''.join(
        '\t'+s+'\n' for s in body)


def tests(rows):
    for n,line in enumerate(rows):
        key,*args=line.split()
        if key=='scene':
            flags,index=map(int,args)
            names='scene_admission vectors native_hints typography images tier2_text'.split()
            inputs=', '.join(f'{x}: {flag(flags & (1<<i))}' for i,x in enumerate(names))
            yield case(f'scene_{n}',[f'return at_scene_headers({inputs})=={index}'])
        elif key=='plan':
            nodes,bindings,events,mask,paint,edges=args
            inputs=f'nodes: {lit(nodes)}, events: {lit(events)}'
            yield case(f'plan_{n}',[
                f'if at_sources_select({inputs}, images: true, all: false)!={mask}: return false',
                f'if at_plan_uses_image_load({inputs})!={bit(mask)}: return false',
                f'if at_sources_symbol_paint({lit(bindings)})!={bit(paint)}: return false',
                f'return at_sources_edges({lit(bindings)})=={bit(edges)}'])
        elif key=='select':
            nodes,events,images,all_,mask=args
            yield case(f'select_{n}',[f'return at_sources_select(nodes: {lit(nodes)}, events: {lit(events)}, images: {bit(images)}, all: {bit(all_)})=={mask}'])
        elif key in ['edges','paths','emit']:
            if key=='edges': call='at_sources_image_edges('
            if key=='paths': call=f'at_sources_attach(image_load: {bit(args[0])}, '
            if key=='emit':
                mask=int(args[0])
                call=f'at_sources_emit(load: {flag(mask&1)}, error: {flag(mask&2)}, '
            yield writer(f'{key}_{n}',call,args[-1])
        elif key=='api':
            swift,err,src,expected=args
            size=len(expected)//2
            call=f'at_sources_image_api(source: input, swift: {bit(swift)}, edit status: status.as_mut_slice(), edit dst: buf.as_mut_slice()'
            yield case(f'api_{n}',[
                f'let input={lit(src)}','var status: FixedArray[u32, 1]=fixed_new()',
                f'var buf: FixedArray[u8, {size+1}]=fixed_new()',f'buf[{size}]=77',
                f'if {call}.take_mut({size-1}))!=-{size}: return false',
                f'for i in 0..<{size}:','\tif buf[i]!=0: return false',
                f'if {call}.take_mut({size}))!={size}: return false',
                f'return status[0]=={err} and buf[{size}]==77 and buf.as_slice().eq_at(0, {lit(expected)})'])
        elif key=='asset':
            flags,copy=map(int,args)
            calls=[(0,True),(1,flags&1)]
            if flags&1: calls.append((2,True))
            if flags&4: calls.append((3,flags&2))
            if copy: calls.append((4,False))
            body=['var job: FixedArray[u32, 3]=fixed_new()']
            for i,(op,ok) in enumerate(calls):
                want=calls[i+1][0] if i+1<len(calls) else 5+copy
                body.append(f'if at_sources_assets(edit job: job.as_mut_slice(), generation: 11, sequence: {i}, action: {op}, copy: {flag(flags&4)}, direct: false, ok: {flag(ok)})!={want}: return false')
            yield case(f'asset_{n}',body+['return true'])
        elif key=='recipe':
            sim,data=args
            yield writer(f'recipe_{n}',f'at_sources_recipes(simulator: {bit(sim)}, ',data)
        elif key=='swift':
            dev,host,out,sdk,triple,module,cache,data=args
            call=(f'at_vectors_emit(root: b"/workspace", dir: {lit(out)}, sdk: {lit(sdk)}, '
                  f'triple: {lit(triple)}, module_dir: {lit(module)}, cache: {lit(cache)}, '
                  f'development: {bit(dev)}, host: {bit(host)}, ')
            yield writer(f'swift_{n}',call,data)
        elif key=='join':
            i,base,data=args
            call=['at_sources_asset_dir','at_sources_archive','at_sources_join'][int(i)]
            leaf='leaf: b"apple/swift/ImageLoad.swift", ' if i=='2' else ''
            yield writer(f'join_{n}',f'{call}(base: {lit(base)}, '+leaf,data)
        elif key=='sdk':
            yield writer(f'sdk_{n}','at_sources_sdk_name(',args[0])
        else:
            raise ValueError(key)


def bit(n):
    return flag(int(n))


def lit(x):
    data=bytes.fromhex(x) if x!='-' else b''
    return 'b"'+''.join(f'\\x{b:02x}' for b in data)+'"'


def writer(name,call,expected):
    n=len(expected)//2
    body=[f'var buf: FixedArray[u8, {n+1}]=fixed_new()',f'buf[{n}]=91']
    if n:
        body.extend([f'if {call}edit dst: buf.as_mut_slice().take_mut({n-1}))!=-{n}: return false',
                     f'for i in 0..<{n}:', '\tif buf[i]!=0: return false'])
    body.extend([f'if {call}edit dst: buf.as_mut_slice().take_mut({n}))!={n}: return false',
                 f'return buf[{n}]==91 and buf.as_slice().eq_at(0, {lit(expected)})'])
    return case(name,body)


def vector_edges():
    for host in (False,True):
        actions=[0,1,2,3] if host else [0,3]
        for stop in actions[1:]+[4]:
            body=['var job: FixedArray[u32, 3]=fixed_new()']
            for i,action in enumerate(actions):
                want=5 if action==stop else (actions+[4])[i+1]
                call=f'at_sources_vector_step(edit job: job.as_mut_slice(), generation: 9, sequence: {i}, action: {action}, host: {flag(host)}, ok: {flag(action!=stop)})'
                if action==0:
                    body.extend([f'if {call.replace("9,","0,")}!=6: return false',
                                 f'if {call.replace("as_mut_slice()","as_mut_slice().take_mut(2)")}!=6: return false'])
                else:
                    body.extend([f'if {call.replace("9,","1,")}!=6: return false',
                                 f'if {call.replace(f"sequence: {i}", "sequence: 0")}!=6: return false',
                                 f'if {call.replace(f"action: {action}", "action: 0")}!=6: return false'])
                body.append(f'if {call}!={want}: return false')
                if action==stop: break
            body.append(f'return at_sources_vector_step(edit job: job.as_mut_slice(), generation: 9, sequence: {i+1}, action: {want}, host: {flag(host)}, ok: true)==6')
            yield case(f'vector_job_{int(host)}_{stop}',body)
    args='root dir sdk triple module_dir cache'.split()
    for j in range(7):
        labels=', '.join(k+(': b"\\xff"' if i==j else ': b"x"' if i==5 and j==6 else ': b""') for i,k in enumerate(args))
        yield case(f'vector_bad_{j}',['var buf: FixedArray[u8, 1]=fixed_new()',
                  f'return at_vectors_emit({labels}, development: false, host: true, edit dst: buf.as_mut_slice())==0'])
