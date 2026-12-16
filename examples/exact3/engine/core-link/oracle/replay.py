import json, struct

def paired(*columns):
    # Python 3.9 lacks strict zip. Never silently truncate an oracle row.
    if len({len(c) for c in columns}) != 1:
        raise ValueError('mismatched vector columns')
    return zip(*columns)

def literal(data):
    if isinstance(data,str): data=data.encode()
    return 'b"'+''.join('\\x%02x'%x for x in data)+'"'

def flag(v): return str(v).lower()

def array(lines,name,values):
    n=max(1,len(values))
    lines.append(f'var {name}: FixedArray[u32, {n}]=fixed_new()')
    if values:
        data=literal(struct.pack('<'+'I'*len(values),*values))
        lines.extend([f'let {name}_le={data}',f'for i in 0..<{n}:',f'\t{name}[i]={name}_le.read_u32_le(i*4)'])
    return name+'.as_slice()'+('' if values else '.take(0)')

def case(row):
    op,*args=row
    lines=['facets fuel']
    def check(expr,want):
        lines.append(f'if {expr}!={flag(want)}: return false')
    if op=='images':
        label,a,*ans=args
        lines.append('let kinds='+literal(a))
        for name,want in paired(('images','native_views','vectors'),ans):
            check('cl_plan_uses_'+name+'(kinds)',want)
    elif op=='features':
        kinds,parents,bindings,n,f,s,ans=args
        par=array(lines,'parents',parents)
        bs=array(lines,'bindings',bindings)
        lines.append('let kinds='+literal(kinds))
        counts=f'faces: {n}, families: {f}, stacks: {s}'
        for name,sub,want in paired(('paragraphs','color_scheme','accent_color','custom_fonts','font_typography','android_typography'),
            [f'kinds:, parents: {par}',bs,bs,counts,counts+f', bindings: {bs}',counts+f', bindings: {bs}, kinds:, parents: {par}'],ans):
            check('cl_plan_uses_'+name+'('+sub+')',want)
    elif op in ('font','tags'):
        rows,pool,*ans=args
        arr=array(lines,'rows',rows)
        lines.append('let pool='+literal(pool))
        if op=='tags':
            for name,want in paired(['select','video'],ans):
                check('cl_plan_uses_'+name+'(rows: '+arr+', pool:)',want)
        else:
            expected=ans[0] or []
            n=len(expected)
            lines.append(f'var dst: FixedArray[u8, {max(32,n)}]=fixed_new()')
            call=f'cl_serialize_custom_font_stacks(rows: {arr}, pool:, edit dst: dst.as_mut_slice()'
            if n:
                lines.extend([f'for cut in 0..<{n}:',f'\tif {call}.take_mut(cut))!=CP_DISPLAY_NONE: return false'])
            check(call+')',n)
            if n:
                lines.append(f'return dst.as_slice().eq_at(0,{literal(expected)})')
                return lines
    elif op=='command':
        name,argc,flags,sid,code=args
        ends=array(lines,'ends',[0]*(sid+1)+[len(name)])
        check(f'cl_scan_commands(ends: {ends}, text: {literal(name)}, code: {literal(code)})',sum(1<<i for i,x in enumerate(flags) if x))
        check(f'cl_command(name: {literal(name)}, argc: {argc})',sum(1<<i for i,x in enumerate(flags) if x))
    elif op in ('queries','surface'):
        rows,text,pool,want,*extra=args
        if extra:
            trans,angles,android=extra
            aa=array(lines,'angles',angles)
            check(f'cl_android_transforms(translation: {flag(trans)},angles: {aa})',android)
        words=array(lines,'rows',rows)
        cap=2*(len(rows)+len(pool))+8
        lines+=[f'var w: FixedArray[u32, {len(rows)}]=fixed_new()',f'var dst: FixedArray[u64, {cap}]=fixed_new()']
        call=f'cl_{op}(p: {words},text: {literal(text)},pool: {literal(pool)},edit w: w.as_mut_slice(),edit dst: dst.as_mut_slice()'
        check(call+'.take_mut(0))',4294967294)
        check(call+')',want)
    elif op=='bodies':
        rows,pool,session,dev,result=args
        spans=array(lines,'rows',rows)
        expected=next(iter(result.values())).encode()
        lines.extend([f'var order: FixedArray[u32, {max(1,len(rows)//2)}]=fixed_new()',
                      f'var steps: FixedArray[u64, {max(1,2*len(pool))}]=fixed_new()',
                      f'var dst: FixedArray[u8, {max(1024,len(expected))}]=fixed_new()'])
        expr=f'cl_body_links(rows: {spans},pool: {literal(pool)},session: {flag(session)},development: {flag(dev)}, edit order: order.as_mut_slice(),edit steps: steps.as_mut_slice(), edit dst: dst.as_mut_slice()'
        check(expr+'.take_mut(10))',2<<32)
        check(expr+')',len(expected)+((1<<32) if 'Err' in result else 0))
        lines.append(f'return dst.as_slice().eq_at(0,{literal(expected)})')
        return lines
    elif op=='nodes':
        tabs,nodes,events,rows,ends,pool,flags,sites=args
        n=array(lines,'nodes',nodes)
        a=array(lines,'rows',rows)
        e=array(lines,'ends',ends)
        lines.extend(['let pool='+literal(pool),f'var marks: FixedArray[u32, {len(nodes)//7}]=fixed_new()', 'var sites: FixedArray[u32, 64]=fixed_new()'])
        check(f'cl_nodes(tabs: {literal(tabs)}, nodes: {n}, rows: {a}, ends: {e}, pool:, edit marks: marks.as_mut_slice())',int(flags[0])+2*flags[1])
        lines.append(f'let count=cl_refresh(nodes: {n}, rows: {a}, pool:, events: {literal(events)}, edit sites: sites.as_mut_slice())')
        check('count',len(sites)//3)
        check('(count!=0)',flags[2])
        for i,x in enumerate(sites): check(f'sites[{i}]',x)
    elif op=='manifest':
        flags,status,raw,answer=args
        lines.append('var dst: FixedArray[u8, 256]=fixed_new()')
        call=f'cl_app_manifest(flags: {flags},completion: 0,path: b"manifest-case.json",data: b"",edit dst: dst.as_mut_slice())'
        check(call,2 if flags else 0)
        call=f'cl_app_manifest(flags: {flags},completion: {status},path: b"manifest-case.json",data: {literal(raw)},edit dst: dst.as_mut_slice()'
        if 'Err' in answer:
            msg=answer['Err']
            n=len(msg.encode())
            check(call+f'.take_mut({n-1}))',4)
            check(call+')',(n<<32)|3)
            lines.append(f'return dst.as_slice().eq_at(0,{literal(msg)})')
            return lines
        check(call+')',int(answer['Ok']))
    elif op=='value_grant':
        flags,rows,text,answer=args
        a=array(lines,'rows',rows)
        want=int(answer['Ok']) if 'Ok' in answer else (2 if answer['Err'].startswith('copyText takes') else 3)
        check(f'cl_value_grant(flags: {flags},rows: {a},text: {literal(text)})',want)
    elif op=='targets':
        tag,choices,mask=args
        opts=','.join(f'{k}: {flag(x)}' for k,x in paired(('images','tier','native','scene','literal','enabled'),choices))
        check(f'cl_target(tag: {tag},{opts})',mask)
    elif op=='collection':
        facts,answer=args
        lines.append(f'var dst: FixedArray[u8, {len(answer)}]=fixed_new()')
        call=f'cl_emit_collection(f: {literal(facts)},edit dst: dst.as_mut_slice()'
        check(call+f'.take_mut({len(answer)-1}))',4294967295)
        check(call+')',len(answer))
        lines.append(f'return dst.as_slice().eq_at(0,{literal(answer)})')
        return lines
    elif op=='product':
        facts,data,mask,answer=args
        fields=array(lines,'facts',facts)
        check(f'as_u32(cl_masks({fields}))',mask)
        lines.append(f'var buf: FixedArray[u8, {len(answer)}]=fixed_new()')
        check(f'cl_data(f: {literal(data)}, edit dst: buf.as_mut_slice())',len(answer))
        lines.append(f'return buf.as_slice().eq_at(0,{literal(answer)})')
        return lines
    elif op=='cli':
        from cli import cli_case
        return cli_case(*args,lines,array,literal,check)
    elif op=='box_lower':
        row,word,original,(tag,a,b)=args
        fields=array(lines,'row',row)
        lines.append('var dst: FixedArray[u32, 2]=fixed_new()')
        check(f'cl_box_lower(row: {fields},word: {literal(word)},original: {literal(original)},edit dst: dst.as_mut_slice())',tag)
        check('dst[0]',a)
        check('dst[1]',b)
    elif op=='font_eval':
        words,dst=args
        src=array(lines,'src',words)
        lines.extend([f'var stack: FixedArray[u32, {4*(len(words)//5-1)}]=fixed_new()',
                      'var dst: FixedArray[u32, 3]=fixed_new()'])
        check(f'cl_eval_font_ops(src: {src}, edit stack: stack.as_mut_slice(), edit dst: dst.as_mut_slice())',0)
        for i,v in enumerate(dst): check(f'dst[{i}]',v)
        lines.append('src[0]=src[0]|65536')
        check(f'cl_eval_font_ops(src: {src}, edit stack: stack.as_mut_slice(), edit dst: dst.as_mut_slice())',0)
        for i,v in enumerate(dst): check(f'dst[{i}]',v)
    elif op=='dimension':
        row,size,root,op=args
        key=array(lines,'key',row)
        check(f'cl_lower_dimension(row: {key},size: {size})',2**64-1 if op is None else (op[0]<<32)|root)
        if op and op[0]==7: check(f'cl_axis({row[1]})',op[1])
    elif op=='table':
        keys,ids=args
        data=array(lines,'keys',sum(keys,[]))
        expected=array(lines,'ids',ids)
        lines.extend([f'var rows: FixedArray[u32, {len(keys)*5}]=fixed_new()', 'var count: u32=0',
                      f'for j in 0..<{len(keys)}:', '\tlet key=keys.as_slice().tail(j*5).take(5)',
                      '\tvar st: FixedArray[u32, 3]=fixed_new()', '\tvar slot: u32=0',
                      '\tfor step in 0..<count+5:',
                      '\t\tlet q=cl_table(put: true,id: 0,count:,key:,item: rows.as_slice().tail(slot*5).take(5),same: false,edit state: st.as_mut_slice())',
                      '\t\tif q==2: slot=st[1]', '\t\telse if q==3:',
                      '\t\t\tfor u in 0..<5:', '\t\t\t\trows[count*5+u]=key[u]', '\t\t\tcount+=1',
                      '\t\telse if q==0: break','\t\telse if q!=1 and q!=5: return false',
                      '\tif st[0]!=0 or st[2]!=ids[j]: return false'])
        check('count',max(ids))
    elif op=='math':
        row,answer,env=args
        lines+=['var row: FixedArray[u64, 5]=fixed_new()','var dst: FixedArray[u8, 128]=fixed_new()']
        for i,x in enumerate(row): lines.append(f'row[{i}]={x}')
        check(f'cl_reads_env({literal([0,row[0]])})',env)
        check(f'cl_format_op(row: row.as_slice(), edit dst: dst.as_mut_slice().take_mut({len(answer)-1}))',4294967295)
        check('cl_format_op(row: row.as_slice(), edit dst: dst.as_mut_slice())',len(answer))
        lines.append(f'return dst.as_slice().eq_at(0,{literal(answer)})')
        return lines
    elif op=='combine':
        kind,size,fixed,root,added=args
        lines.append('var dst: FixedArray[u32, 5]=fixed_new()')
        check(f'cl_combine(kind: {kind}, fixed: {fixed}, size: {size}, edit dst: dst.as_mut_slice())',len(added))
        if added: check('dst[0]',added[0][0])
        if root is not None:
            for i,w in enumerate(added[1][:3]+[root],1): check(f'dst[{i}]',w)
    elif op=='box_supports':
        check(f'cl_box_supports({args[0]})',args[1])
    elif op=='returns':
        check(f'cl_returns(code: {literal(args[0])},start: {args[1]})',args[2])
    elif op=='blur':
        n,blur,bits,answer=args
        check(f'cl_blur(count: {n},blur: {flag(blur)},radius: {bits})',4294967296 if answer is None else answer)
    elif op=='units':
        bits,scale,want=args
        check(f'cl_units(bits: {bits}, scale: {scale})',4294967296 if want is None else want)
    elif op=='placement':
        (s,a),(e,b),ans=args
        check(f'cl_grid_placement(start: {s}, a: {a}, end: {e}, b: {b})',2**64-1 if ans is None else ans[0]+(ans[1]<<32))
    elif op=='terminal':
        source,data,want=args
        n=len(want.encode())
        lines.append(f'var dst: FixedArray[u8, {n}]=fixed_new()')
        call=f'cl_terminal_module(links: {literal(source)},data: {flag(data)},edit dst: dst.as_mut_slice()'
        check(call+f'.take_mut({n-1}))',4294967295)
        check(call+')',n)
        lines.append(f'return dst.as_slice().eq_at(0,{literal(want)})')
        return lines
    elif op=='configure':
        ids,responses,answer=args
        a=array(lines,'ids',ids)
        for term in (0,1):
            lines.extend([f'var state{term}: FixedArray[u32, 3]=fixed_new()',f'var order{term}: FixedArray[u32, {max(1,len(ids))}]=fixed_new()'])
            def poll(ok,req):
                check(f'cl_grid_configure(ids: {a},terminal: {flag(bool(term))},accepted: {flag(ok)},edit state: state{term}.as_mut_slice(),edit order: order{term}.as_mut_slice())',req)
            poll(False,int(bool(ids)))
            for i,ok in enumerate(responses):
                check(f'state{term}[0]',i)
                poll(ok,4 if not ok else 1 if i+1<len(ids) else term+2)
                if not ok: break
            if answer is not None:
                check(f'state{term}[1]',len(answer))
                for j,x in enumerate(answer):
                    check(f'order{term}[{j}]',len(ids)-1-ids[::-1].index(x))
            else: assert not all(responses)
    elif op in ('tracks','template'):
        css,runs=args
        n=sum(count for _,count in runs) if runs is not None else 4097
        lines.append(f'var dst: FixedArray[u32, {max(5,n*5)}]=fixed_new()')
        if op=='template':
            lines.append('var ends: FixedArray[u32, 2]=fixed_new()')
            check(f'cl_template_append(css: {literal(css)}, index: 0, edit ends: ends.as_mut_slice(), edit words: dst.as_mut_slice())',4294967295 if runs is None else 0)
            check('ends[1]',0 if runs is None else 5*n)
        else:
            check(f'cl_tracks(s: {literal(css)}, edit dst: dst.as_mut_slice())',4294967295 if runs is None else n)
        at=0
        for row,count in (runs or []):
            lines.append(f'for k in {at}..<{at+count}:')
            for j,v in enumerate(row):lines.append(f'\tif dst[k*5+{j}]!={v}: return false')
            at+=count
    elif op=='clipboard':
        module,named,shadowed,counts,answer=args
        arities=array(lines,'counts',counts)
        want=['None','Some(exact_core_plan::admit_clipboard::<false>)','Some(exact_core_plan::admit_clipboard::<true>)'].index(answer)
        check(f'cl_clipboard_link(module: {flag(module)}, named: {flag(named)}, shadowed: {flag(shadowed)}, counts: {arities})',want)
    elif op=='grant':
        required,counts,manifest,result=args
        arities=array(lines,'counts',counts)
        if 'Ok' in result: want=int(result['Ok'])
        else: want={'copyText takes one text argument':2,'copyText(text) requires the clipboard.write grant in app.json':3}[result['Err']]
        check(f'cl_clipboard_writer(required: {flag(required)}, arities: {arities}, manifest: {literal(manifest)})',want)
        flags=(4096 if required else 0)|(8192 if any(x!=1 for x in counts) else 0)
        check(f'cl_manifest(flags: {flags}, manifest: {literal(manifest)})',want)
    elif op=='layers':
        rows,offsets,pool,flags,ids,press,needed=args
        ends=array(lines,'ends',offsets)
        lines.append(f'var scratch: FixedArray[u32, {max(4,4*(len(rows)//3))}]=fixed_new()')
        arr=array(lines,'rows',rows)
        mask=sum(1<<i for i,x in enumerate(flags) if x)
        lines.append('var dst: FixedArray[u32, 32]=fixed_new()')
        check(f'cl_decode_layers(rows: {arr}, ends: {ends}, pool: {literal(pool)}, edit scratch: scratch.as_mut_slice(), edit ids: dst.as_mut_slice())',mask+(len(ids)<<32))
        for i,x in enumerate(ids): check(f'dst[{i}]',x)
        lines.append(f'let n=cl_press(rows: {arr}, ends: {ends}, pool: {literal(pool)}, edit ids: dst.as_mut_slice())')
        check('n',len(press))
        check('(n!=0)',needed)
        for i,x in enumerate(press): check(f'dst[{i}]',x)
    elif op=='layout':
        flags,word=args
        args=', '.join(k+': '+flag(v) for k,v in paired(['layout','flex','grid','columns','buttons','tier2'],flags))
        lines.append(f'var dst: FixedArray[u8, {len(word)}]=fixed_new()')
        check('cl_layout_link('+args+', edit dst: dst.as_mut_slice().take_mut('+str(len(word)-1)+'))',4294967295)
        check('cl_layout_link('+args+', edit dst: dst.as_mut_slice())',len(word))
        lines.append(f'return dst.as_slice().eq_at(0,{literal(word)})')
        return lines
    elif op=='dev_catalogue':
        account,expr=args
        lines.append(f'var dst: FixedArray[u8, {len(expr)}]=fixed_new()')
        call=f'cl_dev_catalogue(accounts: {flag(account)},edit dst: dst.as_mut_slice()'
        check(call+f'.take_mut({len(expr)-1}))',4294967295)
        check(call+')',len(expr))
        lines.append(f'return dst.as_slice().eq_at(0,{literal(expr)})')
        return lines
    elif op=='dev':
        mask,tabs,accounts,want,separate,theme=args
        lines.append(f'let result=cl_development(base: {mask}, tabs: {literal(tabs)}, accounts: {flag(accounts)})')
        check('as_u32(result)',want)
        check('as_u32(result>>32)',31+32*separate+64*theme)
        check('((result&137438953472)!=0)',separate)
        check('((result&274877906944)!=0)',theme)
    elif op=='tier':
        rows,pool,kinds,parents,explicit,answer=args
        array(lines,'rows',rows)
        par=array(lines,'parents',parents)
        lines+=['let kinds='+literal(kinds),'let pool='+literal(pool),'var dst: FixedArray[u32, 128]=fixed_new()']
        fields=f'edit rows: rows.as_mut_slice(), pool:, kinds:, parents: {par}'
        end='edit sites: dst.as_mut_slice()'
        if answer:
            short=end+f'.take_mut({len(answer)-1})'
            check(f'cl_promotions_skipping({fields}, explicit: {flag(explicit)}, {short})',4294967295)
            if not explicit:
                check(f'cl_plan_tier2_text_promotions({fields}, {short})',4294967295)
                check(f'cl_plan_needs_tier2_text({fields}, {short})',4294967295)
            end+=f'.take_mut({len(answer)})'
        check(f'cl_promotions_skipping({fields}, explicit: {flag(explicit)}, {end})',len(answer))
        for i,x in enumerate(answer): check(f'dst[{i}]',x)
        if not explicit:
            check(f'cl_plan_tier2_text_promotions({fields}, {end})',len(answer))
            for i,x in enumerate(answer): check(f'dst[{i}]',x)
            check(f'cl_plan_needs_tier2_text({fields}, {end})',int(bool(answer)))
    elif op=='dictionary':
        key,word=args
        lines.append('var dst: FixedArray[u8, 128]=fixed_new()')
        check(f'cl_dictionary(id: {key}, edit dst: dst.as_mut_slice())',len(word))
        lines.append(f'return dst.as_slice().eq_at(0,{literal(word)})')
        return lines
    elif op=='fetch_link':
        empty,failures,pages,ids,word=args
        a=array(lines,'ids',ids)
        size=len(word)
        lines+=[f'var order: FixedArray[u32, {max(1,len(ids))}]=fixed_new()',f'var dst: FixedArray[u8, {size}]=fixed_new()']
        call=f'cl_fetch_link(empty: {flag(empty)},failures: {flag(failures)},pages: {flag(pages)},ids: {a},edit order: order.as_mut_slice()'
        if ids: check(call+f'.take_mut({len(ids)-1}),edit dst: dst.as_mut_slice())',4294967294)
        call+=',edit dst: dst.as_mut_slice()'
        # No partial buffer may be published, even mid-number or separator.
        lines.extend([f'for cut in 0..<{size}:',f'\tif {call}.take_mut(cut))!=CE_BAD: return false'])
        check(call+')',size)
        lines.append(f'return dst.as_slice().eq_at(0,{literal(word)})')
        return lines
    elif op=='padding':
        id,code,refuse,(ok,reads,arms)=args
        lines+=['var state: FixedArray[u32,3]=fixed_new()',f'let code={literal(code)}']
        def step(reply,req):
            check(f'cl_padding_step(id: {id},code:,reply: {reply},edit state: state.as_mut_slice())',req)
        reply=0
        for word in reads:
            step(reply,1)
            check('state[1]',word)
            reply=word if word in (1,2) else 0
            if reply:
                assert arms.pop(0)==word
                step(reply,2)
                reply=int(not refuse)
        assert not arms
        step(reply,0 if ok else 3)
    elif op=='easing':
        tag,points,answer=args
        lines+=['var p: FixedArray[u64,4]=fixed_new()','var dst: FixedArray[u32,4]=fixed_new()']
        for i,v in enumerate(points): lines.append(f'p[{i}]={v}')
        check(f'cl_easing(tag: {tag},points: p.as_slice(),edit dst: dst.as_mut_slice())',answer[0] if answer else 4294967295)
        if answer and answer[0]==5:
            for i,v in enumerate(answer[1:]): check(f'dst[{i}]',v)
    elif op=='border':
        edits,answer=args
        a=array(lines,'edits',edits)
        check(f'cl_border_roles({a})',answer)
    elif op=='stored':
        keys,ids=args
        array(lines,'keys',sum(keys,[]))
        array(lines,'ids',ids)
        original=[keys[ids.index(i)] for i in range(1,max(ids)+1)]
        array(lines,'original',sum(original,[]))
        lines += [f'var storage: FixedArray[u32, {max(ids)*5+2}]=fixed_new()',
                  'var result: FixedArray[u32, 5]=fixed_new()',
                  f'for j in 0..<{len(keys)}:',
                  '\tlet key=keys.as_slice().tail(5*j).take(5)',
                  '\tvar st: FixedArray[u32,3]=fixed_new()']
        for put,seq in [('true',[1,5,0]),('false',[1,4,5,0])]:
            if put=='false': lines.append('\tfor z in 0..<3: st[z]=0')
            for status in seq:
                lines.append(f'\tif cl_dimension_store(put: {put},id: ids[j],key:,same: false,edit store: storage.as_mut_slice(),edit state: st.as_mut_slice(),edit result: result.as_mut_slice())!={status}: return false')
            lines.append('\tif st[2]!=ids[j]: return false')
        lines.append('\tfor z in 0..<5:')
        lines.append('\t\tif result[z]!=original[5*(ids[j]-1)+z]: return false')
        check('storage[0]',max(ids))
    elif op=='grid_step':
        ids,strings,answer=args
        a=array(lines,'ids',ids)
        lines+=['var words: FixedArray[u32, 20480]=fixed_new()']
        for t in (0,1):
            lines.extend([f'var s{t}: FixedArray[u32,4]=fixed_new()',f'var order{t}: FixedArray[u32,{max(1,len(ids))}]=fixed_new()',f'var ends{t}: FixedArray[u32,{len(ids)+1}]=fixed_new()'])
            def step(css,expected):
                check(f'cl_grid_step(ids: {a},terminal: {flag(bool(t))},parsed: {flag(css is not None)},css: {literal(css or "")},edit state: s{t}.as_mut_slice(),edit order: order{t}.as_mut_slice(),edit ends: ends{t}.as_mut_slice(),edit words: words.as_mut_slice())',expected)
            step(None,int(bool(ids)))
            at=0
            for i,(css,tracks) in enumerate(strings):
                check(f's{t}[0]',i)
                step(css,4 if tracks is None else 1 if i+1<len(ids) else 2+t)
                if tracks is None: break
                for v in tracks:
                    check(f'words[{at}]',v)
                    at+=1
                check(f'ends{t}[{i+1}]',at)
            if answer is not None:
                check(f's{t}[1]',len(answer))
                for j,x in enumerate(answer):
                    check(f'order{t}[{j}]',len(ids)-1-ids[::-1].index(x))
    else: raise ValueError(op)
    return lines+['return true']

def replay(root,only=None):
    tests=[]
    for line in (root/'oracle/vectors.jsonl').read_text().splitlines():
        groups={'grid_step.lsrk':['grid_step'],'dimension_store.lsrk':['table'],'border.lsrk':['border'],'easing.lsrk':['easing'],'padding.lsrk':['padding'],'fetch_link.lsrk':['fetch_link'],'template_store.lsrk':['tracks'],'dimensions.lsrk':['dimension','table','font_eval'],'terminal.lsrk':['terminal'],'configure.lsrk':['configure'],'surface.lsrk':['surface'],'manifest.lsrk':['manifest','value_grant'],'targets.lsrk':['targets'],'collection.lsrk':['collection'],'queries.lsrk':['queries','grant'],'bodies.lsrk':['bodies'],'nodes.lsrk':['nodes'],'press.lsrk':['layers'],'scan.lsrk':['layers','command'],'product.lsrk':['product'],'cli.lsrk':['cli'],'math.lsrk':['math','combine'],'style.lsrk':['placement','returns'],'box_values.lsrk':['units','box_supports','box_lower'],'grid.lsrk':['tracks'],'predicates.lsrk':['images','features','tags'],'tier2.lsrk':['tier','dictionary'],
                'fonts.lsrk':['features','font','tags'],'development.lsrk':['dev','dev_catalogue'],'links.lsrk':['layout'],'native.lsrk':['grant','clipboard','manifest'],'commands.lsrk':['command'],'paint_values.lsrk':['layers','blur']}
        if only in groups and json.loads(line)[0] not in groups[only]: continue
        row=json.loads(line)
        variants=[] if only in ('template_store.lsrk','dimension_store.lsrk') else [row]
        if row[0]=='table' and only in (None,'dimension_store.lsrk'):
            variants.append(['stored',*row[1:]])
        if row[0]=='tracks' and only in (None,'template_store.lsrk'):
            variants.append(['template',*row[1:]])
        for variant in variants:
            body='\n\t'.join(case(variant))
            tests.append(f'@export_abi\npub fn test_cl_{len(tests)}() -> bool:\n\t{body}\n')
    assert tests
    private=(root/'oracle/refusals.lsrk').read_text()
    if only:
        private=''.join('@export_abi'+s for s in private.split('@export_abi')[1:] if ('test_cl_'+only.split('.')[0]+'_') in s)
    for path in sorted((root/'oracle/edges').glob('*.lsrk')):
        if only is None or path.name==only: private+='\n'+path.read_text()
    return '\n'.join(tests)+'\n'+private,len(tests)+private.count('pub fn test_cl_')
