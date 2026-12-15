def arrays(names,values):
    lines=[]
    for name,value in zip(names,values):
        lines.append(f'\tvar {name}: FixedArray[u64, {len(value)}]=fixed_new()')
        lines.extend(f'\t{name}[{i}]={v}' for i,v in enumerate(value) if v!='0')
    return '\n'.join(lines)+'\n'

def replay(lines,literal):
    schema, = [l for l in lines if l.startswith('nodes ')]
    _,nodes,members,defaults,data=schema.split()
    pre=arrays(['nodes','members','defaults'],[x.split(',') for x in (nodes,members,defaults)])
    pre+='\tvar stack: FixedArray[u32, 300]=fixed_new()\n\tvar trace: FixedArray[u32, 150]=fixed_new()\n'
    args='nodes: nodes.as_slice(), members: members.as_slice(), '
    helper='fn gc_content_case(root, expected, numeric: u32, payload: Slice[u8], extent: bool) -> bool:\n'+pre
    helper+=f'''\tif extent:
		if gc_authoring_description_numeric_kind({args}node: root)!=numeric: return false
		let status=gc_authoring_description_check_command_extents({args}defaults: defaults.as_slice(), data: {literal(data)}, root:, edit trace: trace.as_mut_slice(), edit stack: stack.as_mut_slice())
		return status.code==expected
	let result=gc_authoring_description_check_command_value({args}root:, bytes: payload, edit stack: stack.as_mut_slice())
	return result.code==expected
'''
    tests=[]
    for line in lines:
        op,*fields=line.split(' ')
        if op=='command':
            node,code,raw,_=fields
            args=f'root: {node}, expected: {code}, numeric: 0, payload: {literal(raw)}, extent: false'
        elif op=='extent':
            node,kind,code=fields
            args=f'root: {node}, expected: {code}, numeric: {kind}, payload: b"", extent: true'
        else:
            continue
        tests.append(f'pub fn test_gc_content_{op}_{len(tests)}() -> bool:\n\treturn gc_content_case({args})\n')
    return helper, tests
