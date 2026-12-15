def literal(hexadecimal):
    return 'b"'+''.join(f'\\x{b:02x}' for b in bytes.fromhex(hexadecimal.replace('-','')))+'"'

def array(name, values, kind='u64'):
    assert values
    return [f'var {name}: FixedArray[{kind}, {len(values)}]=fixed_new()']+[
        f'{name}[{i}]={v}' for i,v in enumerate(values) if int(v)]

def fixture(op,v):
    if op=='policy':
        return [f'return gc_schema_policy(hz: {v[0]}, rows: {v[1]})=={v[2]}']
    if op=='hz':
        return [f'return gc_registration_tick_rate(gc_registration_new())=={v[0]}']
    if op in ('admit','describe'):
        rows,text,*rest = v
        raw = rows.split(',')
        data = bytes.fromhex(text)
        result = array('rows',raw)
        makers = rest[0] if op=='admit' else '0'
        result += [f'var table: FixedArray[u32, {len(raw)*2}]=fixed_new()',
                   f'let s=gc_schema_new(hz: 60, page_rows: 512, rows: rows.as_slice(), text: {literal(text)}, makers: {makers}, edit table: table.as_mut_slice())']
        if op=='admit':
            _,code,x,y=rest
            result.append(f'if s.code!={code}: return false')
            for field,value in [('first',x),('second',y)]:
                if value=='-': continue
                if code=='7':
                    result.append(f'if s.{field}!={value}: return false')
                elif code in ('8','9') or field=='second' and code=='6':
                    result.append(f'if rows[s.{field}*4+1]!={value}: return false')
                else:
                    name = literal(value)
                    result.append(f'if not gc_schema_expect_name(rows: rows.as_slice(), text: {literal(text)}, row: s.{field}, expected: {name}): return false')
        else:
            saved,resources,hz,chance,ga,ie,da,di=rest
            result += ['if s.code!=0: return false',
                f'let args=GcHandle(slot: 0, generation: as_u32(gd_fnv1a({literal(ga)})))',
                f'let events=GcHandle(slot: 1, generation: as_u32(gd_fnv1a({literal(ie)})))',
                'let d=gc_schema_description(s:, reg: gc_registration_new(), args:, events:)',
                f'if d.tick_rate!={hz} or d.chance!={chance}: return false',
                'let a=d.arguments','let e=d.input_shapes',
                f'if a.slot!=0 or a.generation!=as_u32(gd_fnv1a({literal(da)})): return false',
                f'if e.slot!=1 or e.generation!=as_u32(gd_fnv1a({literal(di)})): return false']
            for field, lane, ids in [('saved',3,saved),('resources',4,resources)]:
                ids = [] if ids=='-' else ids.split(',')
                result.append(f'if s.{field}!={len(ids)}: return false')
                for i,id in enumerate(ids):
                    result.append(f'if rows[table[{8*i+lane}]*4+1]!={id}: return false')
        return result+['return true']
    raise ValueError(op)

def generate(vectors):
    tests=[]
    for i,line in enumerate(vectors.splitlines()):
        op,*v=line.split()
        body='\n\t'.join(fixture(op,v))
        tests.append(f'pub fn test_gc_schema_{op}_{i}() -> bool:\n\t{body}\n')
    return tests
