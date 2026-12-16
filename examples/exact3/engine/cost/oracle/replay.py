"""Generate zero-argument K tests from the Rust observation stream."""
import json, os, struct
from pathlib import Path

s=Path(os.environ['EC_DIR'])
def literal(b):
    if isinstance(b,str): b=b.encode()
    return 'b"'+''.join(chr(i) if 32<=i<=126 and i not in [34,92] else '\\x%02x'%i for i in b)+'"'
def truth(b):
    return 'true' if b else 'false'
def array(a,name='a'):
    text=literal(b''.join(struct.pack('<Q',v) for v in a))
    return [f'var {name}: FixedArray[u64, {len(a)}]=fixed_new()',f'let {name}bytes={text}',f'for k in 0..<{len(a)}: {name}[k]={name}bytes.read_u64_le(8*k)']
def fn(name,lines):
    return f'\npub fn test_ec_{name}() -> bool:\n\tfacets fuel\n'+'\n'.join('\t'+l for l in lines)+'\n'
def exact(call,data):
    return [f'var buf: FixedArray[u8, {max(1,len(data))}]=fixed_new()',f'if {call}!={len(data)}: return false',f'return base_compare(a: buf.as_slice(), b: {literal(data)})==0']
def render(kind,x,y):
    if kind=='median':
        return array(x)+[f'return ec_median(edit xs: a.as_mut_slice())=={y}']
    if kind in ('ceiling','law','calibration','same'):
        a,b=0,0
        if kind=='ceiling':
            a,b=x
            call=f'ec_ceiling(count: {a}, limit: {b})'
        if kind=='law':
            a,b,o=x
            call=f'ec_law(ratio: f64_from_bits({a}), bound: f64_from_bits({b}), awaited: {truth(o is not None)}, old: f64_from_bits({o or 0}))'
            if o is not None: b=o
        if kind=='calibration': call=f'ec_calibration(empty: {x[0]}, a: {x[1]}, b: {x[2]})'
        if kind=='same': call=f'ec_same(frames: {truth(x[0])}, a: {literal(x[1])}, b: {literal(x[2])})'
        if y is None: return [f'return {call}==0']
        return ['let code='+call]+exact(f'ec_error(code:, a: {a}, b: {b}, edit dst: buf.as_mut_slice())',y)
    if kind=='plan':
        return exact('ec_rows_plan(edit d: buf.as_mut_slice())',y)
    if kind=='font':
        return ['var dst: FixedArray[u32, 3]=fixed_new()',f'if not ec_font(text: {literal(x[0])}, size: f32_from_bits({x[1]}), width: f32_from_bits({x[2]}), offer: 0, edit dst: dst.as_mut_slice()): return false','return '+' and '.join((f'(dst[{j}]&0x7fffffff)>0x7f800000' if v&0x7fffffff>0x7f800000 else f'dst[{j}]=={v}') for j,v in enumerate(y))]
    if kind=='summary':
        expected=[c[k] for c in [y]+y['phases'] for k in ['instructions','wall_ns_median','wall_ns_min']]
        return array(x)+[f'var dst: FixedArray[u64, {len(expected)}]=fixed_new()',f'var scratch: FixedArray[u64, {y["repetitions"]}]=fixed_new()','if not ec_summary(rows: a.as_slice(), edit scratch: scratch.as_mut_slice(), edit dst: dst.as_mut_slice()): return false','return '+' and '.join(f'dst[{j}]=={v}' for j,v in enumerate(expected))]
    if kind=='drive':
        rows,turn,blocked=x
        call='ec_rows_run' if rows else 'ec_run'
        letters=''.join({'open+list-reply':'O','press':'P','list-reply':'L','detail-reply':'D','type':'T','back':'B','send':'S','mutation-reply':'M','refresh-reply':'R'}[label] for label in y['phases'] if label not in ['layout+scene','acknowledge','blocked-publication'])
        lines=['var ops: FixedArray[u8, 64]=fixed_new()',f'let n={call}(turn: {turn}, edit ops: ops.as_mut_slice())',f'if not ec_trace(ops: ops.as_slice().take(n), expected: {literal(y["cmd"])}, labels: {literal(letters)}): return false']
        counts=y['counts']
        actual=y["batches"][-counts[2]:] if counts[2] else []
        lines+=['var totals: FixedArray[u64, 3]=fixed_new()']
        for i,(size,ids) in enumerate(actual):
            lines+=array(ids,'keys'+str(i))
            lines+=[f'var slots{i}: FixedArray[u64, {2*len(ids)}]=fixed_new()',f'let k{i}=ec_changed(rows: keys{i}.as_slice(), edit slots: slots{i}.as_mut_slice())',f'if k{i}!={[v for v in y["pub"] if v][i]}: return false',f'if ec_batch(found: true, blocked: {truth(blocked)}, probe: false, bytes: {size}, changed: k{i}, edit totals: totals.as_mut_slice())!={1+int(blocked)}: return false']
        if rows:
            lines+=['var found=false']+[f'if ec_row_text(turn: {turn}, s: {literal(t)}): found=true' for t in y['texts']]
            lines+=[f'if ec_rows_check(turn: {turn}, n: 10, found:, changed: totals[1])!=0: return false']
        lines+=['return '+' and '.join(f'totals[{j}]=={v}' for j,v in enumerate(counts[:3]))]
        return lines
    raise ValueError(kind)

tests={}
for i,line in enumerate(Path('oracle/vectors.jsonl').read_text().splitlines()):
    kind,x,y=json.loads(line)
    tests[f'{kind}_{i}']=render(kind,x,y)
    if kind=='summary':
        # Rust Values are unordered objects. Serialize the oracle's fields in
        # the documented writer order so all arms check the entire payload.
        values=['instructions','wall_ns_median','wall_ns_min']
        layout=['repetitions',*values,'revisions','changed_nodes','revision_bytes','reads','writes',
                'phases','read_names','write_names','publication_changed_nodes']
        assert set(layout)==set(y)
        ordered={k:y[k] for k in layout}
        ordered['phases']=[{k:r[k] for k in ['name',*values]} for r in y['phases']]
        want=json.dumps(ordered,separators=(',',':')).encode()
        names=[r['name'] for r in y['phases']]+y['read_names']+y['write_names']
        strings=b''.join(struct.pack('<I',len(v.encode()))+v.encode() for v in names)
        meta=[y[k] for k in ['repetitions','revisions','changed_nodes','revision_bytes','reads','writes']]
        meta.extend([len(y['read_names']),len(y['write_names'])])
        size=3*(1+len(y['phases']))
        tests[f'report_{i}']=(array(x)+array(meta,'meta')+array(y['publication_changed_nodes'],'pubs')+
            [f'var stats: FixedArray[u64, {size}]=fixed_new()', f'var scratch: FixedArray[u64, {meta[0]}]=fixed_new()',
             'if not ec_summary(rows: a.as_slice(), edit scratch: scratch.as_mut_slice(), edit dst: stats.as_mut_slice()): return false']+
            exact(f'ec_report(meta: meta.as_slice(), stats: stats.as_slice(), pubs: pubs.as_slice(), names: {literal(strings)}, edit d: buf.as_mut_slice())',want))
    if kind=='drive':
        labels={'open+list-reply':'O','press':'P','list-reply':'L','detail-reply':'D','type':'T',
                'back':'B','send':'S','mutation-reply':'M','refresh-reply':'R','layout+scene':'V',
                'acknowledge':'A','blocked-publication':'K'}
        for label in y['phases']:
            op=ord(labels[label])
            tests[f'label_{op}']=exact(f'ec_phase(op: {op}, edit dst: buf.as_mut_slice())',label)
        for payload in y['bodies']:
            if payload[0]=='[':
                mode=min(2,payload.count('x"'))
                tests[f'body_{mode}']=exact(f'ec_bodies(n: 10, mode: {mode}, edit dst: buf.as_mut_slice())',payload)
            else:
                op=106 if 'x"' in payload else 105
                tests[f'arg_{op}']=exact(f'ec_argument(op: {op}, edit dst: buf.as_mut_slice())',payload)
code=(s/'cost.lsrk').read_text()+Path('oracle/private.lsrk').read_text()
(s/'replay.lsrk').write_text(code+''.join(fn(k,v) for k,v in tests.items()))

def host(kind,x,y):
    if kind=='counter':
        a,b,c,d,e=x
        steps=['var state: FixedArray[u64, 4]=fixed_new()','var dst: FixedArray[u64, 3]=fixed_new()']
        for x0,y0,op in [(0,0,1),(a,b,2),(c,0,1),(d,e,0)]:
            steps.append(f'if ec_bracket(edit state: state.as_mut_slice(), supported: true, success: true, checked: false, value: {x0}, system: {y0}, edit result: dst.as_mut_slice())!={op}: return false')
        steps.append('if '+' or '.join(f'dst[{i}]!={v}' for i,v in enumerate(y))+': return false')
        return steps+[f'if ec_marked(a: {a}, before: {b}, ns: {c}, b: {d}, after: {e}, edit dst: dst.as_mut_slice())!=0: return false','return '+' and '.join(f'dst[{i}]=={v}' for i,v in enumerate(y))]
    if kind=='waiting':
        return ['var p: FixedArray[u64, 47]=fixed_new()', 'var cursor: FixedArray[u64, 2]=fixed_new()',
                'cursor[1]=0xffffffffffffffff',
                f'if ec_waiting(pools: p.as_slice(), size: {x[0]}, link: 0, first: true, edit state: cursor.as_mut_slice()): return false',
                f'return cursor[1]=={y} and cursor[0]==0']
    size,align=x
    idx,block,asked,reused,grown,moved=y
    assert reused and grown and moved
    def effect(op,v):
        return f'ec_resident(edit pools: p.as_mut_slice(), op: {op}, size: {size}, alignment: {align}, value: {v}, edit reply: r.as_mut_slice())'
    return ['var p: FixedArray[u64, 47]=fixed_new()','var r: FixedArray[u64, 2]=fixed_new()',
        f'if ec_class(size: {size}, alignment: {align})!={idx}: return false',
        f'if {effect(0,0)}!=2: return false',f'if {effect(2,16384)}!=0 or p[44]!=16384+{block}: return false',
        f'if ec_asked(edit pools: p.as_mut_slice())!={asked}: return false',
        f'if {effect(1,16384)}!=5 or {effect(0,0)}!=4 or r[0]!=16384: return false',
        f'if {effect(3,0)}!=0 or r[0]!=16384: return false',
        f'if ec_realloc(size: {size}, alignment: {align}, requested: {block})!=0xffffffffffffffff: return false',
        f'return ec_realloc(size: {block}, alignment: {align}, requested: {block*2})=={block}']

with (s/'replay.lsrk').open('a') as f:
    addresses=['var p: FixedArray[u64, 47]=fixed_new()', 'var r: FixedArray[u64, 2]=fixed_new()',
               'p[44]=0x750000', 'p[45]=0x1750000']
    for i,row in enumerate(Path('oracle/host.jsonl').read_text().splitlines()):
        kind,x,y=json.loads(row)
        if kind=='address':
            addresses.extend([f'if ec_resident(edit pools: p.as_mut_slice(), op: 0, size: {x[0]}, alignment: {x[1]}, value: 0, edit reply: r.as_mut_slice())!=0: return false',
                              f'if r[0]!={y[0]} or p[44]!={y[1]}: return false'])
        else:
            f.write(fn(kind+'_'+str(i),host(kind,x,y)))
    assert len(addresses)>4
    f.write(fn('address',addresses+['return true']))
