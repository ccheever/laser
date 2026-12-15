"""Generate executable K assertions only from recorded input/output pairs."""
import json
from pathlib import Path
import re

groups = {
    'journal_io':['journal_io.lsrk'],
    'seed':['seed.lsrk'],
    'failure_view':['failure_view.lsrk'],
    'canonical':['vendor/base/digest.lsrk','canonical.lsrk'],
    'index':['index.lsrk'],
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
    elif group=='seed':
        for reason,want in records('seed'):
            yield f'vfy_seed_case(present: {str(reason is not None).lower()},reason: {literal(reason or "")},want: {literal(want or "")})'
    elif group=='failure_view':
        for tag,index,code,want in records('failure_view'):
            yield f'vfy_guard(kind: {tag}, index: {index}, code: {literal(code)})=={str(want).lower()}'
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
