def literal(s):
    return 'b"'+''.join(chr(v) if 32<=v<=126 and v not in (34,92) else f'\\x{v:02x}'
                         for v in (s.encode() if isinstance(s,str) else s))+'"'

def flag(b):
    return str(bool(b)).lower()

def group(name,body,init=()):
    assert body,name
    fields=[f'pub fn test_sw_{name}() -> bool:','\tfacets no_gc, fuel']
    fields.extend('\t'+line for line in init)
    fields.extend('\tif '+line+': return false' for line in body)
    return '\n'.join(fields+['\treturn true',''])

def build_cases(rows):
    checks=[]
    spans=[]
    for row in rows:
        if row[0]=='range':
            _,a,b,answer=row
            spans.append(f'sw_changed(before: {literal(a)}, after: {literal(b)}, edit span: span.as_mut_slice())!={int(bool(answer))}')
            if answer:
                spans.extend(f'span[{i}]!={v}' for i,v in enumerate(answer['range']))
        if row[0]!='build':continue
        _,op,old,key,item,reopened,res=row
        checks.append(f'sw_build(op: {op}, old: {literal(old)}, fresh: {literal(key)}, input: {int(bool(item))}, reopened: {flag(reopened)}, edit keys: keys.as_mut_slice(), edit steps: steps.as_mut_slice())!=1')
        prev=res['previous_key']
        checks.append(f'not keys.as_slice().eq_at(0,{literal(res["key"]+(prev or ""))})')
        words=[len(res['key']), int(prev is not None), len(res['steps'])]
        for step in res['steps']:
            name=step['name']
            tag=['','publication','page'].index(name)
            checks.append(f'sw_name(tag: steps[{len(words)}], edit dst: dst.as_mut_slice())!={len(name)}')
            checks.append(f'not dst.as_slice().eq_at(0,{literal(name)})')
            assert not step['inputs'] or step['inputs']==[item]
            words += [tag,int(step['status']=='reused'),len(step['inputs']),int(step.get('elapsed_ms') is not None)]
        checks.extend(f'steps[{i}]!={v}' for i,v in enumerate(words))
    return group('ranges',spans,['var span: FixedArray[u32,4]=fixed_new()'])+group(
        'steps',checks,['var keys: FixedArray[u8,128]=fixed_new()','var steps: FixedArray[u32,11]=fixed_new()','var dst: FixedArray[u8,16]=fixed_new()'])
