def array(name, elements, ty='u32'):
    lines = [f'var {name}: FixedArray[{ty}, {max(1,len(elements))}]=fixed_new()']
    lines.extend(f'{name}[{i}]={v}' for i,v in enumerate(elements) if int(v))
    return '\n\t'.join(lines)


def case(i, op, args, result):
    head = f"pub fn test_web_derives_{op}_{i}() -> bool:\n\tfacets fuel\n\t"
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
