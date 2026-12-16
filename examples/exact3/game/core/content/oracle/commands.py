def arrays(names,values):
    lines=[]
    for name,value in zip(names,values):
        lines.append(f'\tvar {name}: FixedArray[u64, {len(value)}]=fixed_new()')
        lines.extend(f'\t{name}[{i}]={v}' for i,v in enumerate(value) if v!='0')
    return '\n'.join(lines)+'\n'

def replay(lines,literal):
    schema, = [l for l in lines if l.startswith('nodes ')]
    _,nodes,members,defaults,data,spans,names=schema.split(' ')
    pre=arrays(['nodes','members','defaults','spans'],[x.split(',') for x in (nodes,members,defaults,spans)])
    pre+='\tvar stack: FixedArray[u32, 300]=fixed_new()\n\tvar trace: FixedArray[u32, 150]=fixed_new()\n'
    args='nodes: nodes.as_slice(), members: members.as_slice(), '
    helper='fn gc_content_case(root, expected, numeric: u32, payload, message: Slice[u8], extent: bool) -> bool:\n'+pre
    helper+=f'''\tif extent:
		if gc_authoring_description_numeric_kind({args}node: root)!=numeric: return false
		let status=gc_authoring_description_check_command_extents({args}defaults: defaults.as_slice(), data: {literal(data)}, root:, edit trace: trace.as_mut_slice(), edit stack: stack.as_mut_slice())
		if status.code!=expected: return false
		var diagnostic: FixedArray[u8, 2048]=fixed_new()
		let size=gc_content_extent_text(r: status, tool: b"tool", nodes: nodes.as_slice(), spans: spans.as_slice(), names: {literal(names)}, trace: trace.as_slice(), stack: stack.as_slice(), edit dst: diagnostic.as_mut_slice())
		return size==message.len and gc_content_same(a: diagnostic.as_slice().take(size), b: message)
	let result=gc_authoring_description_check_command_value({args}root:, bytes: payload, edit stack: stack.as_mut_slice())
	if result.code!=expected: return false
	var text: FixedArray[u8, 2048]=fixed_new()
	let n=gc_content_command_text(r: result, nodes: nodes.as_slice(), spans: spans.as_slice(), names: {literal(names)}, stack: stack.as_slice(), edit dst: text.as_mut_slice())
	return n==message.len and gc_content_same(a: text.as_slice().take(n), b: message)
'''
    tests=[]
    for line in lines:
        op,*fields=line.split(' ')
        if op=='command':
            node,code,raw,error=fields
            args=f'root: {node}, expected: {code}, numeric: 0, payload: {literal(raw)}, message: {literal(error)}, extent: false'
        elif op=='extent':
            node,kind,code,error=fields
            args=f'root: {node}, expected: {code}, numeric: {kind}, payload: b"", message: {literal(error)}, extent: true'
        else:
            continue
        tests.append(f'pub fn test_gc_content_{op}_{len(tests)}() -> bool:\n\treturn gc_content_case({args})\n')
    return helper, tests


def edges(lines, literal):
    # Reuse the stock projection and the exact message comparison. A second
    # graph leaves the original command and extent fixtures unchanged.
    helper, tests = replay([line[5:] for line in lines if line.startswith('edge_')], literal)
    def rename(source):
        return source.replace('gc_content_case(', 'gc_content_edge_case(').replace(
            'test_gc_content_command_', 'test_gc_content_edge_')
    return rename(helper), [rename(test) for test in tests]
