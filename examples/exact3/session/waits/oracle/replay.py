"""Generate compact K cases at the compiler, plan and scope boundaries."""
import json,re,struct
from pathlib import Path

def literal(s):
    if isinstance(s,str): s=s.encode()
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in s)+'"'

def table(names):
    offsets=[4*(len(names)+1)]
    for s in names: offsets.append(offsets[-1]+len(s.encode()))
    return literal(struct.pack('<'+'I'*len(offsets),*offsets)+''.join(names).encode())

def values(v):
    a,b,c=(v+['','',''])[:3]
    return f'count: {len(v)}, value: {literal(a)}, left: {literal(b)}, right: {literal(c)}'

def output(call,expected):
    msg=expected.get('Ok',expected.get('Err',''))
    status=len(msg.encode())+((5<<32) if 'Err' in expected else 0)
    return [f'if {call}edit dst: dst.as_mut_slice())!={status}: return false',
            f'if not dst.as_slice().eq_at(0,{literal(msg)}): return false']

def array(name,n,ty='u32'):
    return f'var {name}: FixedArray[{ty},{max(n,1)}]=fixed_new()'

def check(a,expected):
    return [f'if {a}[{i}]!={x}: return false' for i,x in enumerate(expected)]

def case(row):
    op,*args,res=row
    if op=='decode':
        source,ty,types,fields,names,meta,data=args
        lines=[array('rows',3*33*(len(source.encode())+1)),array('meta',1)]
        for label,seq in [('ty',types),('fields',fields)]:
            lines.append(array(label,len(seq)))
            lines.extend(f'{label}[{i}]={v}' for i,v in enumerate(seq) if v)
        lines.append(f'let size=obs_decode(s: {literal(source)}, root: {ty}, observed: true, types: ty.as_slice(), fields: fields.as_slice().take({len(fields)}), names: {literal(names)}, edit rows: rows.as_mut_slice(), edit text: dst.as_mut_slice(), edit meta: meta.as_mut_slice())')
        return lines+[f'if meta[0]!={meta} or size!={len(data)}: return false']+check('rows',data)+check('dst',res)
    if op=='observation':
        x,v=args
        return output(f'ses_observation(expression: {literal(x)}, {values(v)}, ',res)
    if op=='evaluate':
        state,answer,vs=args
        vs_error=vs.get('Err','')
        err=vs_error.partition('`: ')[2] if state else answer.get('Err','')
        args=f'state: {str(state).lower()}, failed: {str("Err" in vs).lower()}, expression: b"total == total", answer: {literal(err)}, '
        return output('ses_values('+args,vs if 'Err' in vs else {'Ok':''})+output('ses_evaluate('+args+values(vs.get('Ok',[]))+', ',res)
    if op=='paths':
        names,derives,slots,resources,mutations,rows,pool=args
        lines=[array('rows',len(rows)),array('ids',len(slots))]
        for i,x in enumerate(rows):
            if x: lines.append(f'rows[{i}]={x}')
        call=f'ses_wait_paths(names: {table(names)}, derives: {table(derives)}, slots: {table(slots)}, resources: {table(resources)}, mutations: {table(mutations)}, rows: rows.as_slice().take({len(rows)}), pool: {literal(pool)}, edit indices: ids.as_mut_slice(), '
        if 'Err' in res: return lines+output(call,res)
        return lines+[f'if {call}edit dst: dst.as_mut_slice())!={len(res["Ok"])}: return false']+check('ids',[slots.index(x) for x in res['Ok']])
    if op=='compile':
        x,boolean,probe,(dc,sc,vc,binary)=args
        lines=output(f'ses_wait_probe(expression: {literal(x)}, ',{'Ok':probe})+[array('stack',64),array('spans',4)]
        shape=f'ses_wait_shape(expression: {literal(x)}, derives: {dc}, states: {sc}, views: {vc}, binary: {binary}, edit stack: stack.as_mut_slice(), edit spans: spans.as_mut_slice(), '
        if res=='give one Contract expression': return lines+output(shape,{'Err':res})
        exprs=[x]
        if 5<=binary<=10:
            body=x.removeprefix('((').removesuffix('))') if x.startswith('((') else x
            exprs.extend(s.strip() for s in re.split(r'==|!=|>=|<=|>|<',body,maxsplit=1))
        lines.append(f'if {shape}edit dst: dst.as_mut_slice())!={len(exprs)}: return false')
        src='component A:\n  view:\n    text ""\n'
        suffix='component B:\n  view:\n    text ""'
        augmented=src+'\n'
        labels=[]
        for i,expr in enumerate(exprs):
            name=f'sessionWaitObservation{i}'
            augmented+='  derive '
            labels.extend([len(augmented.encode()),len(name)])
            augmented+=name+' = '+expr+'\n'
        lines.append(array('names',6))
        lines+=output(f'ses_compile_wait(app: {literal(src+suffix)}, expression: {literal(x)}, line: 4, count: {len(exprs)}, spans: spans.as_slice(), edit names: names.as_mut_slice(), ',{'Ok':augmented+suffix})
        lines+=check('names',labels)
        if isinstance(res,list) or x=='draft':
            lines+=output(f'ses_wait_admit(expression: {literal(x)}, kind: {res[0] if isinstance(res,list) else 6}, boolean: {str(boolean).lower()}, ',{'Ok':''} if isinstance(res,list) else {'Err':res})
        return lines
    assert op=='read'
    names,paths,v,slots,owned,derives,kinds=args
    lines=[array('bindings',len(slots)),array('fresh',len(derives),'u8')]
    call=f'ses_observed(paths: {table(paths)}, slots: {table(slots)}, owned: {literal(owned)}, values: {len(v)}, edit bindings: bindings.as_mut_slice(), edit unsettled: fresh.as_mut_slice(), '
    if len(paths)!=len(v):return lines+output(call,res)
    lines+=output(call,{'Ok':''})
    lines+=check('bindings',[paths.index(s) if not flag and s in paths else 4294967295 for s,flag in zip(slots,owned)])
    lines+=check('fresh',[1]*len(derives))
    if 'does not decode' in res.get('Err',''):
        return lines+output(f'ses_wait_decode_error(path: {literal(paths[0])}, ',res)
    for i,name in enumerate(names):
        call=f'ses_wait_execute(derives: {table(derives)}, name: {literal(name)}, lowered: {literal([1]*len(derives))}, '
        if name not in derives:return lines+output(call,res)
        ix=derives.index(name)
        lines.append(f'if {call}edit dst: dst.as_mut_slice())!={ix}: return false')
        call=f'ses_wait_result(index: {i}, kind: {kinds[ix]}, is_bool: {str(kinds[ix]==1).lower()}, '
        lines+=output(call,res if i==0 and kinds[ix]!=1 else {'Ok':''})
    return lines

def suite(small=False,extras=True):
    if extras:
        for path in sorted(Path('oracle').glob('*_tests.lsrk')):
            assert Path(path.stem.removesuffix('_tests')+'.lsrk').is_file()
            yield path.read_text()
    for i,line in enumerate(Path('oracle/cases.jsonl').read_text().splitlines()):
        row=json.loads(line)
        if small and row[0]=="decode": continue
        lines=[array('dst',512,'u8')]+case(row)+['return true']
        yield f'pub fn test_ses_{row[0]}_{i}() -> bool:\n\t'+'\n\t'.join(lines)+'\n'
