def array(name, elements, ty='u32'):
    lines = [f'var {name}: FixedArray[{ty}, {max(1,len(elements))}]=fixed_new()']
    lines.extend(f'{name}[{i}]={v}' for i,v in enumerate(elements) if int(v))
    return '\n\t'.join(lines)


def case(i, op, args, result, byte_text):
    head = f"pub fn test_web_derives_{op}_{i}() -> bool:\n\tfacets fuel\n\t"
    if op in ('order','sensitive'):
        values=list(bytes.fromhex(result))
        n=len(values)
        lines=[head+array('rows',args[1].split(','))]
        if op=='order':
            lines.append(f'var dst: FixedArray[u32, {n}]=fixed_new()')
            lines.extend(f'dst[{j}]=4294967295' for j in range(n))
            call=f'web_derives_inputs(text: {byte_text(args[0])}, spans: rows.as_slice(), edit indices: dst.as_mut_slice()'
            lines.append(f'if {call}.take_mut({n-1}))!=-1: return false')
            lines.extend(f'dst[{j}]=4294967295' for j in range(n))
            lines.append(f'if {call})!={n}: return false')
        else:
            kinds,_,text,first=args
            lines.append(f'var dst: FixedArray[u8, {n}]=fixed_new()')
            lines.extend(f'dst[{j}]=255' for j in range(n))
            call=f'web_derives_first_sensitive(kinds: {byte_text(kinds)}, rows: rows.as_slice(), text: {byte_text(text)}, credential: 0, edit marked: dst.as_mut_slice()'
            lines.append(f'if {call}.take_mut({n-1}))!=-1: return false')
            lines.append(f'if {call})!={first}: return false')
        lines.append('return '+' and '.join(f'dst[{j}]=={x}' for j,x in enumerate(values)))
        return '\n\t'.join(lines)+'\n'
    if op == 'field':
        auto, sensitive, data = args
        values = list(bytes.fromhex(data))
        return head + array('buf', values, 'u8') + f"""
	return web_derives_field(value: buf.as_slice().take({len(values)}), autocomplete: {auto}, sensitive: {sensitive})=={int(result,16)}
"""
    carried, words, expected = args
    checks = ' and '.join(f'marks[{i}]=={v}' for i,v in enumerate(bytes.fromhex(result)))
    return head+array('ops', words.split(','))+f"""
	var seed: FixedArray[u32, 1]=fixed_new()
	var marks: FixedArray[u8, 5]=fixed_new()
	let n=web_visit_writes(carried: {carried}, limit: 6, program: ops.as_slice(), urls: seed.as_slice(), seeds: seed.as_slice(), edit marked: marks.as_mut_slice())
	return n=={expected} and {checks}
"""


def writer(i, op, args, result, literal):
    n=len(result)//2
    lines=['facets fuel',f'var dst: FixedArray[u8, {max(n,1)}]=fixed_new()']
    def words(name, values):
        rows=values.split(',') if values else []
        lines.append(array(name,rows))
        return f'{name}.as_slice().take({len(rows)})'
    if op=='validation':
        mode,dev,r,e,t=args
        call=f"web_derives_validation(mode: {mode}, development: {dev}, rows: {words('rows',r)}, edges: {words('edges',e)}, text: {literal(t)}"
    elif op=='resource':
        wire,id,paged=args
        call=f'web_derives_resource(op: {wire}, id: {id}, paged: {paged}'
    elif op=='project':
        value,ops=args
        call=f"web_derives_project(value: {literal(value)}, ops: {words('ops',ops)}"
    elif op=='call':
        id,flags=args
        call=f'web_derives_call(id: {id}, flags: {flags}, shift: 2, field: 3, values: b"v,i"'
    elif op=='definition':
        id,flags=args
        call=f'web_derives_definition(id: {id}, flags: {flags}, params: b"v,i", raw: b"v", quoted: b"\\\"label\\\"", deps: b"[s0,v]", locals: {words("locals","1,3")}'
    call+=', edit dst: dst.as_mut_slice()'
    if n:lines.append(f'if {call}.take_mut({n-1}))!=-1: return false')
    lines.append(f'if {call}.take_mut({n}))!={n}: return false')
    lines.append(f'return dst.as_slice().eq_at(0,{literal(result)})' if n else 'return true')
    return f'pub fn test_web_derives_{op}_{i}() -> bool:\n\t'+'\n\t'.join(lines)+'\n'
