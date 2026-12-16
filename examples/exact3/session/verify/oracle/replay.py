"""Generate executable K assertions only from recorded input/output pairs."""
import json
from pathlib import Path
import re

groups = {
    'journal_io':['journal_io.lsrk'],
    'seed':['seed.lsrk'],
    'failure_view':['failure_view.lsrk'],
    'canonical':['vendor/base/digest.lsrk','canonical.lsrk'],
    'pages':['vendor/base/digest.lsrk','pages.lsrk'],
    'index':['index.lsrk'],
    'stream':['vendor/base/text.lsrk','stream.lsrk'],
    'statics':['vendor/base/text.lsrk','statics.lsrk'],
    'inventory':['vendor/base/fields.lsrk','vendor/base/number.lsrk',
                 'vendor/base/text.lsrk','inventory.lsrk'],
}

groups['scene']=groups['inventory']+['scene_checks.lsrk']
groups['child']=groups['scene']+['statics.lsrk','vendor/kernel-style/debug_data.lsrk',
    'vendor/num/writer.lsrk','vendor/kernel-style/position_try.lsrk',
    'vendor/kernel-style/debug.lsrk','child.lsrk']

groups["key"]=groups["child"]+["key.lsrk"]

groups['world']=groups['scene']+['world.lsrk']

groups['history']=groups['scene']+['history.lsrk']

groups['orbit']=groups['scene']+['vendor/base/digest.lsrk','orbit.lsrk']
groups['symmetry']=groups['scene']+['symmetry.lsrk']

groups['replay']=groups['scene']+['statics.lsrk','vendor/base/radix.lsrk','vendor/base/pull.lsrk','vendor/base/json.lsrk','replay.lsrk']
groups['authored']=groups['child']+groups['replay']+['vendor/session-checks/'+s+'.lsrk' for s in [
    'syntax/shared','syntax/lex/lib','syntax/lex/text','syntax/lex/debug_ranges','syntax/lex/type_display',
    'debug','failure','faults','body','wire']]+['authored.lsrk']

groups['call_failures']=groups['scene']+['call_failures.lsrk']

groups['requests']=groups['scene']+['statics.lsrk','requests.lsrk']

groups['failure_replay']=groups['child']+['failure_replay.lsrk']

groups['call_ordering']=groups['scene']+['call_ordering.lsrk']

groups['results']=groups['replay']+['call_ordering.lsrk','results.lsrk']

math_sources=sorted(str(p) for p in Path('vendor/base/libm').glob('*.lsrk'))
groups['properties']=groups['child']+groups['replay']+math_sources+['properties.lsrk']

groups['facts']=groups['child']+['requests.lsrk','facts.lsrk']

groups['served']=groups['scene']+['served.lsrk']

groups['urls']=groups['child']+['urls.lsrk']

groups['walk']=groups['child']+['requests.lsrk','walk.lsrk']

groups['lib']=groups['facts']+['lib.lsrk']

def literal(data):
    if isinstance(data,str):
        data=data.encode()
    return 'b"' + ''.join('\\x%02x' % x for x in data) + '"'

def records(name):
    return [json.loads(row) for row in Path(f'oracle/{name}.jsonl').read_bytes().splitlines()]

def cases(group):
    if group=='canonical':
        for core,key,force,expected,digest in records('vectors'):
            yield (f'vfy_compare(core: {literal(core)}, present: {str(key is not None).lower()}, '
                   f'key: {literal(key or [])}, force: {str(force).lower()}, expected: {literal(expected)}, '
                   f'sha: {literal(digest)})')
    elif group=='pages':
        for core,key,force,expected,digest in records('vectors'):
            yield f'vfy_paged_case(s: {literal(expected)},want: {literal(digest)},force: {str(force).lower()})'
    elif group=='child':
        for typ,*row in records('child'):
            if typ=='note':
                data,printed,want=map(literal,row)
                yield f'vfy_note_case(data: {data},printed: {printed},expected: {want})'
            if typ=='parse':
                data,kind,path,key,val,inputs=row
                yield f'vfy_journal_case(data: {literal(data)},kind: {kind},path: {literal(path)},key: {key},value: {literal(val)},inputs: {literal(inputs)})'
            if typ=='record':
                op,path,key,cp,want=row
                yield f'vfy_record_case(op: {op},path: {literal(path)},key: {key},checkpoint: {literal(cp)},expected: {literal(want)})'
    elif group=='world':
        for typ,*args in records('world'):
            if typ=='same':
                s,t,x,expected=args
                yield f'vfy_same_call(target1: b"t",target2: {literal(t)},source1: {literal("α")},source2: {literal(s)},args1: b"\\x01",args2: {literal([x])})=={str(expected).lower()}'
            if typ=='line':
                kind,count,source,why,expected=args
                yield f'vfy_fixed_case(kind: {kind},count: {count},source: {literal(source)},why: {literal(why)},expected: {literal(expected)})'
    elif group=='call_failures':
        for late,items,r,c,o in records(group):
            t=bytes(a+2*b for a,b in items)
            yield f'vfy_calls_case(late: {str(late).lower()},tickets: {literal(t)},releases: {r},cancelled: {c},outcomes: {o})'
    elif group=='requests':
        for count,detail in records(group):
            yield f'vfy_http_case(count: {count},detail: {literal(detail)})'
    elif group=='failure_replay':
        for row in records(group):
            args=','.join(name+': '+literal(value) for name,value in zip(('method','url','target','kind','detail','trigger','failure','quoted','source'),row))
            yield f'vfy_admit_case({args})'
    elif group=='authored':
        for method,url,body,want in records(group):
            yield f'vfy_issued_case(method: {literal(method)},url: {literal(url)},body: {literal(body)},expected: {literal(want)})'
    elif group=='call_ordering':
        for count,detail in records(group):
            yield f'vfy_order_case(count: {count},detail: {literal(detail)})'
    elif group=='results':
        for count,detail in records(group):
            yield f'vfy_result_case(count: {count},detail: {literal(detail)})'
    elif group=='properties':
        for x,tag,bits,text in records(group):
            yield f'vfy_written_case(raw: {literal(x)},tag: {tag},bits: {bits},text: {literal(text)})'
    elif group=='lib':
        for pattern,n,want in records(group):
            yield f'vfy_root_case(s: {literal(pattern)},n: {n},want: {literal(want)})'
    elif group=='walk':
        for tag,s,n,want in records(group):
            yield f'vfy_walk_case(tag: {tag},s: {literal(s)},n: {n},want: {literal(want)})'
    elif group=='urls':
        for value,ok,idx in records(group):
            yield f'vfy_url_case(s: {literal(value)},ok: {str(ok).lower()},n: {idx})'
    elif group=='served':
        for value,tag in records(group):
            yield f'vfy_serve(op: 3,a: false,b: false,x: {literal(value)},n: 0,m: 0)=={tag}'
    elif group=='facts':
        for tag,count,states,detail in records(group):
            yield f'vfy_fact_case(tag: {tag},count: {count},states: {states},detail: {literal(detail)})'
    elif group=='replay':
        for x,quoted,ok,y in records('replay'):
            yield f'vfy_step_case(input: {literal(x)},quote: {str(quoted).lower()},ok: {str(ok).lower()},expected: {literal(y)})'
    elif group=='seed':
        for reason,want in records('seed'):
            yield f'vfy_seed_case(present: {str(reason is not None).lower()},reason: {literal(reason or "")},want: {literal(want or "")})'
    elif group=='failure_view':
        for tag,index,code,want in records('failure_view'):
            yield f'vfy_guard(kind: {tag}, index: {index}, code: {literal(code)})=={str(want).lower()}'
    elif group=='stream':
        for source,expected in records('scan'):
            yield f'vfy_stream_case(source: {literal(source)}, expected: {literal(expected)})'
    elif group=='statics':
        for source,expected in records('scan'):
            yield f'vfy_scan_case(source: {literal(source)}, expected: {literal(expected)})'
    elif group=='inventory':
        for path,name,tag in records('inventory'):
            yield f'vfy_static_class(path: {literal(path)}, name: {literal(name)})=={tag}'
            yield f'vfy_static_class(path: {literal(path)}, name: b"-")==0'
            yield f'vfy_static_class(path: b"-", name: {literal(name)})==0'

def trace(stream):
    rows=records("index")
    stored=[]
    print("@export_abi\npub fn test_vfy_trace() -> bool:",file=stream)
    for field,kind,size in [('job','u64',6),('heads','u32',16),('links','u32',16),('hashes','u32',16)]:
        print(f'  var {field}: FixedArray[{kind}, {size}]=fixed_new()',file=stream)
    for i,(digest,data,found,merges,collisions) in enumerate(rows):
        calls=[([],[],0)]
        for row,(old_digest,old_data,old_id) in enumerate(stored):
            calls.append((old_digest,old_data,old_id))
            if old_id==found: break
        for step,(previous,payload,index) in enumerate(calls):
            status=2 if step+1<len(calls) else (4 if found is None else 3)
            print(f'  if vfy_index(edit job: job.as_mut_slice(), edit heads: heads.as_mut_slice(), '
                  f'edit links: links.as_mut_slice(), edit hashes: hashes.as_mut_slice(), '
                  f'digest: {literal(digest)}, bytes: {literal(data)}, saved_digest: {literal(previous)}, '
                  f'saved: {literal(payload)}, index: {index})!={status}: return false',file=stream)
            if status==2: print(f'  if job[3]!={step+1}: return false',file=stream)
        if found is None: stored.append((digest,data,i))
        else: print(f'  if job[5]!={found}: return false',file=stream)
        print(f'  if job[0]!={len(stored)} or job[1]!={merges} or job[2]!={collisions}: return false',file=stream)
    print('  return true',file=stream)
    return len(rows)

def k_source(path):
    # Pull only the three writer functions that debug.lsrk calls. Keep the
    # original vendor files intact, including unrelated number and CSS code.
    body=Path(path).read_text()
    deps={'vendor/num/writer.lsrk':['num_byte','num_char'],
          'vendor/kernel-style/position_try.lsrk':['ks_append']}
    selected={'syntax/shared':['CS_NONE'],'syntax/lex/lib':['cs_bytes'],
              'syntax/lex/text':['CsScalar','cs_decode','cs_invalid_utf8'],
              'syntax/lex/type_display':['cs_debug_unicode','cs_debug_char','cs_type_word'],
              'failure':['ses_append'],'faults':['SES_NONE']}
    if path.startswith('vendor/session-checks/'):
        name=path.split('session-checks/')[1][:-5]
        if name in selected:
            body='\n'.join(re.search(r'^(?:fn|const|record) '+item+r'\b.*(?:\n[ \t].*)*',body,re.M)[0] for item in selected[name])
    if path in deps:
        body='\n'.join(re.search(r'^fn '+name+r'\(.*(?:\n\t.*)*',body,re.M)[0] for name in deps[path])
    return body.splitlines()

def join(program,tests,group=None):
    selected = [group] if group else list(groups)
    sources = list(dict.fromkeys(p for key in selected for p in groups[key]))
    lines = [line.expandtabs(2) for p in sources for line in k_source(p)
             if not line.startswith('from ')]
    src = '\n'.join(lines)+'\n'
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',src,re.M)
    assert len(names)==len(set(names))
    program.write_text(src)
    counts = {}
    with tests.open('w') as stream:
        print(src,file=stream)
        for key in selected:
            file = {'canonical':'tests','statics':'scan_tests'}.get(key,key+'_tests')
            print(Path(f'oracle/{file}.lsrk').read_text(),file=stream)
            if key=='key':
                counts[key]=key_replay(stream)
                continue
            if key in ('orbit','symmetry'):
                counts[key]=sym_replay(stream,key)
                continue
            if key=='scene':
                counts[key]=scene_replay(stream)
                continue
            if key=='index':
                counts[key]=trace(stream)
                continue
            samples=list(cases(key))
            counts[key]=len(samples)
            for i,expr in enumerate(samples):
                print('@export_abi',file=stream)
                print(f'pub fn test_vfy_{key}_{i}() -> bool:',file=stream)
                print(f'  return {expr}',file=stream)
    return counts

def scene_replay(stream):
    rows=records("scene")
    for i,row in enumerate(rows):
        def emit(line):
            print('  '+line,file=stream)
        print(f'@export_abi\npub fn test_vfy_scene_{i}() -> bool:',file=stream)
        if row[0]=='scroll':
            _,tag,attrs,result=row
            emit(f'var bits=vfy_scroll(state: 0, tag: true, name: {literal(tag)}, literal: false, value: b"")')
            emit('var chosen: u32=0')
            for j,(attr,value) in enumerate(attrs):
                present=str(value is not None).lower()
                emit(f'let next{j}=vfy_scroll(state: bits, tag: false, name: {literal(attr)}, literal: {present}, value: {literal(value or "")})')
                emit(f'if ((bits^next{j})&4)!=0: chosen={j+1}')
                emit(f'bits=next{j}')
            if result is None:
                emit('return (bits&1)==0')
            else:
                test_id,reader,text=result
                expected=1+2*int(reader)+4*int(test_id is not None)
                emit(f'if bits!={expected}: return false')
                if test_id is not None:
                    choices=[f'chosen=={j+1}' for j,pair in enumerate(attrs) if pair==['testId',test_id]]
                    emit(f'if not ({" or ".join(choices)}): return false')
                emit(f'return vfy_says(kind: {64 if reader else 32}, expected: {literal(text)})')
        else:
            _,node,flags,takes,inert,covered,frame,bounds,hits,checked=row
            emit('var job: FixedArray[u64, 9]=fixed_new()')
            args=f'flags: {flags}, item: true, takes: {takes}, inert: {inert}, covered: {covered}, frame: {frame}, '.lower()
            args+=', '.join(f'{k}: f32_from_bits({b})' for k,b in zip('xywh',bounds))
            emit(f'let op=vfy_pointer(edit job: job.as_mut_slice(), op: 0, {args}, hit: VFY_ABSENT, descendant: false)')
            if hits is not None:
                emit('if op!=1: return false')
                for j,hit in enumerate(hits):
                    value=hit if hit is not None else 1<<32
                    emit(f'if vfy_pointer(edit job: job.as_mut_slice(), op: 1, {args}, hit: {value}, descendant: false)!={2 if j==4 else 1}: return false')
                    emit(f'if job[{4+j}]!={value}: return false')
                emit('return job[0]==1')
            elif takes:
                emit(f'return op==1 and vfy_pointer(edit job: job.as_mut_slice(), op: 1, {args}, hit: {node}, descendant: true)==3')
            else:
                emit('return op==3 and job[0]==0')
    return len(rows)

def key_replay(stream):
    rows=records('key')
    for i,(kind,*args) in enumerate(rows):
        def emit(stmt):
            print('  '+stmt,file=stream)
        print(f'@export_abi\npub fn test_vfy_key_{i}() -> bool:',file=stream)
        if kind=='hash':
            emit(f'return vfy_hash(s: {literal(args[0])})=={args[1]}')
            continue
        emit('var dst: FixedArray[u8,1024]=fixed_new()')
        if kind=='state':
            work,entries,router,result=args
            buf=bytearray()
            cuts=[]
            for fields in entries:
                if not work: fields+=['',[]]
                for field in fields:
                    cuts.append(len(buf))
                    buf.extend(field.encode() if isinstance(field,str) else field)
                cuts.append(len(buf))
            emit(f'var cuts: FixedArray[u32,{max(1,len(cuts))}]=fixed_new()')
            emit(f'var ids: FixedArray[u32,{max(1,len(entries))}]=fixed_new()')
            for j,c in enumerate(cuts):
                emit(f'cuts[{j}]={c}')
            call=(f'vfy_state(work: {str(work).lower()},buf: {literal(buf)},router: {literal(router)},'
                  f'cuts: cuts.as_slice().take({len(cuts)}),edit order: ids.as_mut_slice().take_mut({len(entries)}),')
        elif kind=='image':
            bits,result=args
            emit('var bits: FixedArray[u32,4]=fixed_new()')
            for j,c in enumerate(bits):
                emit(f'bits[{j}]={c}')
            call='vfy_image(boxes: bits.as_slice(),'
        else:
            op,a,b,c,x,y,z,result=args
            call=f'vfy_key_text(op: {op},a: {a},b: {b},c: {c},x: {literal(x)},y: {literal(y)},z: {literal(z)},'
        emit(f'let expected={literal(result)}')
        emit(f'let size={call}edit dst: dst.as_mut_slice().take_mut(0))')
        emit('if size!=as_u64(expected.len): return false')
        emit(f'let n={call}edit dst: dst.as_mut_slice().take_mut(expected.len))')
        emit('return n==size and dst.as_slice().eq_at(0,expected)')
    return len(rows)

def sym_replay(stream,group):
    rows=records(group)
    for i,row in enumerate(rows):
        def emit(line):
            print('  '+line,file=stream)
        print(f'@export_abi\npub fn test_vfy_{group}_{i}() -> bool:',file=stream)
        if group=='symmetry':
            world,collection,events,entities,eligible,reasons=row
            emit('var job: FixedArray[u64,7]=fixed_new()')
            for e,name,x,ordinal,s,n in [[0,'','',0,world,collection]]+events:
                emit(f'if vfy_sym_event(edit job: job.as_mut_slice(),event: {e},name: {literal(name)},value: {literal(x)},ordinal: {ordinal},string: {str(s).lower()},number: {str(n).lower()})==0: return false')
            emit('var dst: FixedArray[u8,160]=fixed_new()')
            emit('var count: u32=0')
            emit('for i in 0..<6:')
            emit('  let n=vfy_reason(job: job.as_slice(),i:,edit dst: dst.as_mut_slice())')
            emit('  if n==0: continue')
            for j,reason in enumerate(reasons):
                emit(f'  if count=={j} and (n!={len(reason.encode())} or not dst.as_slice().eq_at(0,{literal(reason)})): return false')
            emit('  count+=1')
            emit(f'return count=={len(reasons)} and vfy_eligible(entities: {entities},reasons: as_u64(count))=={str(eligible).lower()}')
            continue
        data,cells,expected,digest,stored,distinct,scope=row
        m=len(cells)
        emit(f'var rows: FixedArray[u32,{m}]=fixed_new()')
        for j,c in enumerate(cells):
            if c: emit(f'rows[{j}]={c}')
        emit(f'var tab: FixedArray[u32,{m//3}]=fixed_new()')
        emit('var totals: FixedArray[u64,2]=fixed_new()')
        emit('var hash: FixedArray[u8,32]=fixed_new()')
        cap=max(len(expected),len(scope.encode()))
        emit(f'var dst: FixedArray[u8,{cap}]=fixed_new()')
        call=f'vfy_orbit(data: {literal(data)},rows: rows.as_slice(),edit table: tab.as_mut_slice(),edit counts: totals.as_mut_slice(),'
        for length,status in [(len(expected)-1,1),(len(expected),2)]:
            emit(f'if {call}edit bytes: dst.as_mut_slice().take_mut({length}),edit digest: hash.as_mut_slice())!={status}: return false')
            emit(f'if totals[0]!={len(expected)} or totals[1]!={stored}: return false')
        emit(f'if not hash.as_slice().eq_at(0,{literal(digest)}) or not dst.as_slice().eq_at(0,{literal(expected)}): return false')
        seen=set()
        for j in range(0,m,6):
            if cells[j]==3:
                key=bytes(data[cells[j+1]:cells[j+2]]).decode()
                emit(f'if tab[{j//3+1}]!={0 if key in seen else distinct[key]}: return false')
                seen.add(key)
        assert seen==set(distinct)
        d=len(distinct)
        emit(f'var ends: FixedArray[u32,{max(1,d)}]=fixed_new()')
        emit(f'var distinct: FixedArray[u64,{max(1,d)}]=fixed_new()')
        payload=b''
        for j,name in enumerate(sorted(distinct)):
            payload+=name.encode()
            emit(f'ends[{j}]={len(payload)}')
            emit(f'distinct[{j}]={distinct[name]}')
        emit(f'let n=vfy_orbit_scope(data: {literal(payload)},ends: ends.as_slice().take({d}),distinct: distinct.as_slice().take({d}),stored: {stored},edit dst: dst.as_mut_slice())')
        emit(f'return n=={len(scope.encode())} and dst.as_slice().eq_at(0,{literal(scope)})')
    return len(rows)
