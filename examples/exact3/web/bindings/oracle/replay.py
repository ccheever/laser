import json
from pathlib import Path

def data(xs):
    return 'b"'+''.join('\\x%02x'%x for x in xs)+'"'

def query_cases():
    cases=[]
    rows=json.loads(Path('oracle/queries.json').read_bytes())
    rows+=json.loads(Path("oracle/target-pairs.json").read_bytes())
    rows+=json.loads(Path("oracle/style-cases.json").read_bytes())
    unique={json.dumps(r):r for r in rows}
    tests=[]
    for i,(op,arg,a,b,value,*rest) in enumerate(unique.values()):
        lines=[]
        def array(name,items):
            lines.append(f'var {name}: FixedArray[u32,{max(len(items),1)}]=fixed_new()')
            for j,x in enumerate(items):
                lines.append(f'{name}[{j}]={x}')
            return f'{name}.as_slice().take({len(items)})'
        flag='true' if value else 'false'
        if op==0:
            lines.append(f'if web_bindings_style(id: {arg}, depends: true, reads: true)!={value}: return false')
        if op==1:
            lines.append(f'if web_bindings_pure({arg})!={flag}: return false')
        if op==2:
            lines.append(f'if web_bindings_scalar_leaf(data: {data(a)}, slots: {data(b)})!={flag}: return false')
            lines.append(f'if web_bindings_direct_read({data(a)})!={rest[0]}: return false')
        if op==3:
            lines.append(f'if web_binding_members_read(data: {data(a)}, owned: {data(b)})!={flag}: return false')
        if op==4:
            args=', '.join(k+': '+array(k,xs) for k,xs in zip(['handlers','scheduled','delivered','special'],b))
            lines.append(f'if web_bindings_fixed_slot(id: {a}, flags: {arg}, {args})!={flag}: return false')
        if op==5:
            nodes=array('nodes',sum(a,[]))
            arms=array('arms',sum(b,[]))
            lines.append(f'if web_bindings_reachable_length(nodes: {nodes}, arms: {arms})!={flag}: return false')
        if op==6:
            lines.append(f'var facts: FixedArray[u64,{len(a)}]=fixed_new()')
            lines.append('var dst: FixedArray[u64,16]=fixed_new()')
            for j,x in enumerate(a): lines.append(f'facts[{j}]={x}')
            expected=len(b) if value==0 else -value
            lines.append(f'if web_binding_stops_read(flags: {arg}, facts: facts.as_slice(), edit dst: dst.as_mut_slice())!= {expected}: return false')
            for j,x in enumerate(b): lines.append(f'if dst[{j}]!={x}: return false')
            writers=(len(a)-1)//3
            first=expected if arg or writers==0 else -10
            call=f'web_bindings_stop_next(flags: {arg}, writers: {writers}, facts: facts.as_slice()'
            lines.append(f'if {call}.take(0), edit dst: dst.as_mut_slice())!= {first}: return false')
            if first==-10:
                lines.append(f'if {call}.take(1), edit dst: dst.as_mut_slice())!= {-6 if value==6 else -11}: return false')
            lines.append(f'if {call}, edit dst: dst.as_mut_slice())!= {expected}: return false')
            for j,x in enumerate(b): lines.append(f'if dst[{j}]!={x}: return false')
        if op==7:
            frames=array('frames',[2,1])
            routes=array('routes',b)
            lines.append(f'if web_bindings_name_guard(data: {data(a)}, frames: {frames}, visit: {arg})!= {value}: return false')
            lines.append(f'if web_bindings_visit_name(data: {data(a)}, frames: {frames}, routes: {routes}, visit: {arg})!={rest[0]}: return false')
        if op in (29,30):
            def loan(name,items):
                lines.append(f'var {name}: FixedArray[u64,{max(1,len(items))}]=fixed_new()')
                for j,x in enumerate(items): lines.append(f'{name}[{j}]={x}')
                return f'{name}.as_slice().take({len(items)})'
            names=['roots','derives','args','pages'] if op==29 else ['roots','handlers','actions','derives','args','pages','init']
            terms={name:loan(name,items) for name,items in zip(names,b)}
            terms['resources']=array('resources',rest[0])
            if op==30: terms['init']=terms.pop('init')
            lines.extend(['var ranges: FixedArray[u64,256]=fixed_new()','var ends: FixedArray[u32,64]=fixed_new()','var stack: FixedArray[u64,256]=fixed_new()','var dst: FixedArray[u64,256]=fixed_new()'])
            if op==29:
                call=f'web_bindings_member_policy(flags: {arg[0]}, common: {arg[1]}, arms: {arg[2]}, data: {data(a)}, owners: {data(rest[1])}, '
                expected=value
            else:
                call=f'web_bindings_reached(router: {arg}, initial: {len(rest[1])}, data: {data(a)}, '
                lines.append('var seeds: FixedArray[u32,256]=fixed_new()')
                for j,x in enumerate(rest[1]): lines.append(f'seeds[{j}]={x}')
                terms['edit seeds']='seeds.as_mut_slice()'
                expected=len(value)
            call+=', '.join(name+': '+expr for name,expr in terms.items())
            call+=', edit ranges: ranges.as_mut_slice(), edit ends: ends.as_mut_slice(), edit stack: stack.as_mut_slice(), edit dst: dst.as_mut_slice())'
            lines.append(f'if {call}!= {expected}: return false')
            if op==30:
                for j,x in enumerate(value): lines.append(f'if dst[{j}]!={x}: return false')
        if op==28:
            size=len(a.encode())
            lines.append(f'var decoded: FixedArray[u8,{max(size,1)}]=fixed_new()')
            lines.append('var result: FixedArray[u32,3]=fixed_new()')
            call=f'web_bindings_symbol(s: {data(a.encode())}, file: {data(b.encode())}, line: {arg[0]}, col: {arg[1]}, edit text: decoded.as_mut_slice().take_mut('
            if size: lines.append(f'if {call}{size-1}), edit dst: result.as_mut_slice())!= -1: return false')
            lines.append(f'if {call}{size}), edit dst: result.as_mut_slice().take_mut(2))!= -1: return false')
            lines.append(f'if {call}{size}), edit dst: result.as_mut_slice())!= {value}: return false')
            if value>=0:
                lines.append(f'if result[1]!={rest[1][0]} or result[2]!={rest[1][1]}: return false')
                lines.append(f'if not decoded.as_slice().eq_at(result[0],{data(rest[0].encode())}): return false')
        if op==31:
            writes,style,site=arg
            prior,text,old=a
            src,name=b
            css,pairs,token=value
            before=array('old',old)
            lines.append(f'var paint: FixedArray[u32,{max(len(pairs),1)}]=fixed_new()')
            lines.append(f'var dst: FixedArray[u8,{len(css)}]=fixed_new()')
            lines.append(f'var tokens: FixedArray[u8,{len(token)}]=fixed_new()')
            call=f'web_bindings_style_publish(writes: {writes}, style: {style}, site: {site}, prior: {data(prior)}, text: {data(text)}, old: {before}, edit pairs: paint.as_mut_slice().take_mut('
            lines.append(f'if {call}{len(pairs)}), edit dst: dst.as_mut_slice().take_mut({len(css)-1}))!= -1: return false')
            if pairs: lines.append(f'if {call}{len(pairs)-1}), edit dst: dst.as_mut_slice())!= -1: return false')
            lines.append(f'if {call}{len(pairs)}), edit dst: dst.as_mut_slice())!={(len(pairs)//2<<32)+len(css)}: return false')
            lines.append(f'if not dst.as_slice().eq_at(0,{data(css)}): return false')
            for j,x in enumerate(pairs): lines.append(f'if paint[{j}]!={x}: return false')
            call=f'web_bindings_style_token(prior: {data(src)}, name: {data(name)}, value: {data(text)}, edit dst: tokens.as_mut_slice().take_mut('
            lines.append(f'if {call}{len(token)-1}))!= -1: return false')
            lines.append(f'if {call}{len(token)}))!={len(token)} or not tokens.as_slice().eq_at(0,{data(token)}): return false')
        if op==27:
            args=', '.join(k+': '+data(s.encode()) for k,s in zip(['value','name','other'],a))
            raw=value.encode()
            lines.append(f'var dst: FixedArray[u8,{max(1,len(raw))}]=fixed_new()')
            call=f'web_bindings_style_text(op: {arg}, {args}, edit dst: dst.as_mut_slice().take_mut('
            if raw: lines.append(f'if {call}{len(raw)-1}))!= -1: return false')
            lines.append(f'if {call}{len(raw)}))!={len(raw)} or not dst.as_slice().eq_at(0,{data(raw)}): return false')
            lines+=['var mask: FixedArray[u64,2]=fixed_new()', 'mask[1]=4']
            lines.append(f'if web_bindings_style_parts(flags: {b}, style: 64, css: {data(a[0].encode())}, edit declared: mask.as_mut_slice())!={rest[0]}: return false')
            lines.append(f'if mask[1]!={4+(b&1)}: return false')
            lines.append('if web_bindings_style_parts(flags: 64, style: 63, css: b"", edit declared: mask.as_mut_slice())!=4 or mask[0]!=0x8000000000000000: return false')
        if op==26:
            spans=array('spans',b)
            codes=array('codes',rest[0])
            lines.append(f'var dst: FixedArray[u32,{max(len(value),1)}]=fixed_new()')
            call=f'web_bindings_arms(text: {data(a)}, spans: {spans}, codes: {codes}, edit dst: dst.as_mut_slice().take_mut('
            if value: lines.append(f'if {call}{len(value)-1}))!= -1: return false')
            lines.append(f'if {call}{len(value)}))!={len(value)}: return false')
            for j,x in enumerate(value): lines.append(f'if dst[{j}]!={x}: return false')
        if op==25:
            args=', '.join(k+': '+data(s.encode()) for k,s in zip(['subject','v','x','key','a','b'],a))
            raw=value.encode()
            lines.append(f'var dst: FixedArray[u8,{len(raw)}]=fixed_new()')
            call=f'web_bindings_member_region(kind: {arg}, flags: {b}, id: {rest[0]}, {args}, edit dst: dst.as_mut_slice()'
            lines.append(f'if {call}.take_mut({len(raw)-1}))!= -1: return false')
            lines.append(f'if {call})!={len(raw)} or not dst.as_slice().eq_at(0,{data(raw)}): return false')
        if op==23:
            args=', '.join(k+': '+array(k,xs) for k,xs in zip(['delivered','bindings','actions','writes'],rest[0]))
            lines.append(f'var dst: FixedArray[u64,{max(1,len(value))}]=fixed_new()')
            call=f'web_bindings_writers(code: {data(a)}, flags: {data(b)}, {args}, edit dst: dst.as_mut_slice().take_mut('
            if value: lines.append(f'if {call}{len(value)-1}))!= -1: return false')
            lines.append(f'if {call}{len(value)}))!={len(value)}: return false')
            for j,x in enumerate(value): lines.append(f'if dst[{j}]!={x}: return false')
        if op==24:
            table=array('table',b)
            lines.extend(['var dst: FixedArray[u64,16]=fixed_new()',f'var values: FixedArray[u64,{len(rest[0])}]=fixed_new()'])
            for j,x in enumerate(rest[0]): lines.append(f'values[{j}]={x}')
            call=f'web_bindings_stop_lookup(data: {data(a)}, continuous: {str(bool(arg)).lower()}, numeric: b"", rows: {table}, values: values.as_slice(), edit dst: dst.as_mut_slice()'
            if value>0: lines.append(f'if {call}.take_mut({value-1}))!= -9: return false')
            lines.append(f'if {call})!= {value}: return false')
            for j,x in enumerate(rest[1]): lines.append(f'if dst[{j}]!={x}: return false')
        if op==22:
            (count,fields),outer=rest
            ends=array('ends',b)
            lines.extend(['var fast: FixedArray[u64,1]=fixed_new()', 'fast[0]=17','var fields: FixedArray[u32,5]=fixed_new()', f'var dst: FixedArray[u8,{len(value)}]=fixed_new()'])
            call=f'web_bindings_plan_row(site: {fields[0]}, flags: {arg}, deps: {count}, outer: {data(outer.encode())}, text: {data(a)}, ends: {ends}, fast: fast.as_slice().take({fields[2]}), edit fields: fields.as_mut_slice(), edit dst: dst.as_mut_slice()'
            lines.append(f'if {call}.take_mut({len(value)-1}))!= -1: return false')
            lines.append('if fields[1]!=0: return false')
            lines.append(f'if {call})!={len(value)} or not dst.as_slice().eq_at(0,{data(value)}): return false')
            for j,x in enumerate(fields): lines.append(f'if fields[{j}]!={x}: return false')
        if op==21:
            groups,marks=rest
            ends=array('ends',b)
            offsets=array('groups',groups)
            lines.append(f'var marks: FixedArray[u32,{len(marks)}]=fixed_new()')
            lines.append(f'var dst: FixedArray[u8,{max(len(value),1)}]=fixed_new()')
            def invoke(m,n):
                return f'web_bindings_exclusions(item: {data(arg.encode())}, text: {data(a)}, ends: {ends}, groups: {offsets}, edit marks: marks.as_mut_slice().take_mut({m}), edit dst: dst.as_mut_slice().take_mut({n}))'
            lines.append(f'if {invoke(len(marks)-1,len(value))}!= -1: return false')
            if value: lines.append(f'if {invoke(len(marks),len(value)-1)}!= -1: return false')
            lines.append(f'if {invoke(len(marks),len(value))}!={len(value)}: return false')
            lines.append(f'if not dst.as_slice().eq_at(0,{data(value)}): return false')
            for j,x in enumerate(marks): lines.append(f'if marks[{j}]!={x}: return false')
        if op==20:
            ends=array('ends',b)
            size=len(b)+arg
            lines.append(f'var dst: FixedArray[u32,{max(1,size)}]=fixed_new()')
            call=f'web_bindings_versions(text: {data(a)}, ends: {ends}, navigation: {str(bool(arg)).lower()}, edit dst: dst.as_mut_slice().take_mut('
            if size: lines.append(f'if {call}{size-1}))!= -1: return false')
            lines.append(f'if {call}{size}))!={len(value)}: return false')
            for j,x in enumerate(value): lines.append(f'if dst[{j}]!={x}: return false')
        if op==18:
            args=', '.join(k+': '+array(k,xs) for k,xs in zip(['ops','derives','reads','owned','regions'],a))
            lines.append(f'if web_bindings_selection(flags: {arg}, {args})!={value}: return false')
        if op==19:
            lines.append(f'if web_bindings_dead_arm(kind: {arg}, tag: {a[0]}, payload: {a[1]}, index: {b})!={flag}: return false')
        if op==16:
            lines.append(f'if web_bindings_style_action(id: {arg}, flags: {a})!={value}: return false')
        if op==17:
            lines.append(f'if web_bindings_css({data(a.encode())})!={value}: return false')
        if op==13:
            args=', '.join(k+': '+array(k,xs) for k,xs in zip(['nodes','regions','bindings'],b))
            lines.append(f'if web_bindings_passive(flags: {arg}, code: {data(a[0])}, kinds: {data(a[1])}, owned: {data(a[2])}, {args})!={flag}: return false')
        if op==14:
            args=f'flags: {arg}, enclosing: {data(a.encode())}, key: {data(b.encode())}'
            lines.append(f'if web_bindings_row_action(op: 0, {args})!={value}: return false')
            if value: lines.append(f'if web_bindings_row_action(op: 1, {args})!={rest[0]}: return false')
        if op==15:
            text=value.encode()
            lines.append(f'var fast: FixedArray[u64,{max(len(a),1)}]=fixed_new()')
            for j,x in enumerate(a): lines.append(f'fast[{j}]={x}')
            lines.append(f'var dst: FixedArray[u8,{len(text)}]=fixed_new()')
            call=f'web_bindings_row(id: {arg}, flat: {str(rest[0]).lower()}, fast: fast.as_slice().take({len(a)}), version: {data(b[0].encode())}, body: {data(b[1].encode())}, env: {data(b[2].encode())}, edit dst: dst.as_mut_slice()'
            lines.append(f'if {call}.take_mut({len(text)-1}))!= -1: return false')
            lines.append(f'if {call})!={len(text)}: return false')
            lines.append(f'if not dst.as_slice().eq_at(0,{data(text)}): return false')
        if op==12:
            rows=array('layout',rest[0])
            for var,t in zip(['steps','mem','heap','tmp','aux','text','schema'],['u64','u32','u8','u8','u32','u8','u8']):
                lines.append(f'var {var}: FixedArray[{t},512]=fixed_new()')
            params=', '.join('edit '+var+': '+var+'.as_mut_slice()' for var in ['steps','mem','heap','tmp','aux','text','schema'])
            lines.append(f'if web_bindings_visit_answer(code: {data(a)}, plan: {data(b)}, rows: {rows}, depth: {arg}, name: {data(rest[1].encode())}, {params})!={value}: return false')
        if op==11:
            rows=array('layout',rest[0])
            lines.append('var dst: FixedArray[u8,512]=fixed_new()')
            for var,t in zip(['memo','steps','mem','heap','tmp','aux','text','schema'],['u32','u64','u32','u8','u8','u32','u8','u8']):
                size=arg if var=='steps' and arg else 16384 if arg and var!='memo' else 1024
                lines.append(f'var {var}: FixedArray[{t},{size}]=fixed_new()')
            params=', '.join('edit '+var+': '+var+'.as_mut_slice()' for var in ['memo','steps','mem','heap','tmp','aux','text','schema'])
            call=f'web_bindings_constant(arm: {rest[1] if len(rest)>1 else 1}, code: {data(a)}, plan: {data(b)}, rows: {rows}, {params}, edit dst: dst.as_mut_slice()'
            if arg:
                for loan in sorted({arg-1,256}):
                    expected=-1 if loan<arg else len(value)
                    trial=call.replace('steps.as_mut_slice()',f'steps.as_mut_slice().take_mut({loan})')
                    lines.append(f'if {trial})!={expected}: return false')
            if value: lines.append(f'if {call}.take_mut({len(value)-1}))!= -1: return false')
            lines.append(f'if {call}.take_mut({len(value)}))!={len(value)}: return false')
            if value: lines.append(f'if not dst.as_slice().eq_at(0,{data(value)}): return false')
        if op==10:
            slot,bits,css,ends=b
            for j,index in enumerate(a):
                lines.append(f'if web_bindings_stop_request(count: {arg}, ready: {j})!={index}: return false')
            if "Ok" in value:
                assert len(ends)==len(a)==arg
                lines.append(f'if web_bindings_stop_request(count: {arg}, ready: {arg})!= -1: return false')
                lines.append(f'var bits: FixedArray[u64,{arg}]=fixed_new()')
                for j,item in enumerate(bits): lines.append(f'bits[{j}]={item}')
                end=array('ends',ends)
                text=value['Ok'].encode()
                lines.append(f'var dst: FixedArray[u8,{len(text)}]=fixed_new()')
                call=f'web_bindings_print(slot: {data(slot.encode())}, bits: bits.as_slice(), css: {data(css.encode())}, ends: {end}, edit dst: dst.as_mut_slice()'
                lines.append(f'if {call}.take_mut({len(text)-1}))!= -1: return false')
                lines.append(f'if {call})!={len(text)}: return false')
                lines.append(f'if not dst.as_slice().eq_at(0,{data(text)}): return false')
            else:
                assert len(a)==len(ends)+1 and value['Err']=='mapping refused'
        if op==9:
            args=', '.join(k+': '+array(k,xs) for k,xs in zip(['handlers','scheduled','delivered','special'],a))
            lines.append(f'var dst: FixedArray[u32,{max(value,1)}]=fixed_new()')
            call=f'web_bindings_changing_slots(count: {arg}, {args}, edit dst: dst.as_mut_slice()'
            if value: lines.append(f'if {call}.take_mut({value-1}))!= -1: return false')
            lines.append(f'if {call}.take_mut({value}))!={value}: return false')
            for j,x in enumerate(b): lines.append(f'if dst[{j}]!={x}: return false')
        if op==8:
            flag=str(a).lower()
            lines.append('var dst: FixedArray[u8,200]=fixed_new()')
            lines.append(f'if web_bindings_stop_message(reason: {arg}, continuous: {flag}, edit dst: dst.as_mut_slice().take_mut({value}))!={value}: return false')
            lines.append(f'if not dst.as_slice().eq_at(0,{data(b.encode())}): return false')
            if value>0: lines.append(f'if web_bindings_stop_message(reason: {arg}, continuous: {flag}, edit dst: dst.as_mut_slice().take_mut({value-1}))!= -1: return false')
        assert lines
        tests.extend(lines)
        if 4<=op<=15 or op in (18,20,21,22,23,24,25,26,27,28,29,30,31) or len(tests)>=20 or i==len(unique)-1:
            cases.append(f'pub fn test_web_bindings_query_{i}() -> bool:\n\tfacets fuel\n\t'+'\n\t'.join(tests)+'\n\treturn true\n')
            tests=[]
    return '\n'.join(cases)
