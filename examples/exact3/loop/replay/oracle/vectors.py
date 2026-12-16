"""One generated K test per distinct invocation. Pack binary64 values as bits."""
import json
import struct


def literal(data):
    return 'b"'+''.join('\\x%02x'%v for v in data)+'"'


def words(numbers,width=8):
    return literal(struct.pack('<'+str(len(numbers))+{4:'I',8:'Q'}[width],*numbers))


def load(path):
    return [json.loads(s) for s in sorted({json.dumps(json.loads(line)[1])
                                          for line in path.read_text().splitlines()})]


def generate(rows):
    names='lo_replay_resolve, lo_replay_simulate'
    yield 'from "replay.lsrk" import '+names
    keys=['jobs','names','text','offsets','edges','seconds','early']
    sizes={k:1 for k in keys}
    calls=[]
    for tag,*v in rows:
        if tag=='resolve':
            flags,code=v
            a,b,c=map(json.dumps,flags)
            calls.append(f'lo_replay_resolve(old: {a}, new: {b}, required: {c})=={code}')
            continue
        assert tag=='simulate'
        args=[]
        for name,values in zip(keys,v[:7]):
            sizes[name]=max(sizes[name],len(values))
            if name=='text':
                args.append('text: '+literal(values.encode()))
            elif name=='early':
                args.append('early: '+literal(values))
            else:
                width=4 if name in ('edges','offsets') else 8
                args.append(f'{name}_bytes: '+words(values,width))
        workers,extra,trace,visits,result=v[7:]
        code=0
        if 'Err' in result:
            code=1 if result['Err'].startswith('no job can start') else 2
            assert code==1 or result['Err'].startswith(f'{visits} admission visits exceed')
        args.extend([f'workers: {workers}',f'extra: {json.dumps(extra)}','expected: '+words(trace),
                     f'visits: {visits}', f'finish: {result.get("Ok",0)}',f'code: {code}'])
        calls.append('lo_replay_case('+', '.join(args)+')')
    n=sizes['seconds']
    yield 'fn lo_replay_case(jobs_bytes, names_bytes, text, offsets_bytes, edges_bytes, seconds_bytes, early: Slice[u8], workers: u32, extra: bool, expected: Slice[u8], visits, finish: u64, code: u32) -> bool:'
    yield '\tfacets no_gc, fuel'
    for k in ['jobs','names','offsets','edges','seconds']:
        width=4 if k in ('edges','offsets') else 8
        yield f'\tvar buf_{k}: FixedArray[u{width*8}, {sizes[k]}]=fixed_new()'
        yield f'\tlet n_{k}={k}_bytes.len/{width}'
        yield f'\tfor i in 0..<n_{k}: buf_{k}[i]={k}_bytes.read_u{width*8}_le(i*{width})'
        yield f'\tlet {k}=buf_{k}.as_slice().take(n_{k})'
    loans=[]
    for k,w,size in [('state',8,n),('active',32,n),('eligible',32,n),('ends',64,n),
                     ('trace',64,n*3),('result_words',64,4)]:
        yield f'\tvar {k}: FixedArray[u{w}, {size}]=fixed_new()'
        loans.append(f'edit {k}: {k}.as_mut_slice()')
    yield '\tlet got=lo_replay_simulate(jobs:, names:, text:, offsets:, edges:, seconds:, early:, workers:, extra:, checked: true, '+', '.join(loans)+')'
    yield '''	if got!=code or result_words[0]!=visits or result_words[3]!=finish: return false
	if result_words[2]!=as_u64(expected.len/24): return false
	if result_words[1]!=2*as_u64(seconds.len)*(as_u64(seconds.len)+as_u64(edges.len)): return false
	for i in 0..<expected.len/8:
		if trace[i]!=expected.read_u64_le(i*8): return false
	return true'''
    for i,call in enumerate(calls):
        yield f'pub fn test_lo_replay_{i}() -> bool:'
        yield '\tfacets no_gc, fuel'
        yield '\treturn '+call
