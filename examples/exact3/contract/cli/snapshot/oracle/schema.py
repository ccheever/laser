import shutil
from group_runner import rustc,run,oracle,rust,repo,work
from tree import literal

def schema(build,replay,vectors):
    src=(rust/'contract/cli/src/snapshot/activity_tests.rs').read_text()
    s=src[src.index('fn activity()'):src.index('#[test]')]
    s+='fn fixtures()->(Plan,Plan,Plan,Plan){\n'
    part=src.split('fn shape_digest_tracks_nested_order_types_enums_and_not_presentation() {')[1]
    s+=part[:part.index('    let schema =')]
    s+=part[part.index('    let reordered ='):part.index('    assert_ne!(shape_digest')]
    s+='(base,paint,nested,reordered)\n}\n'
    (work/'activity_inputs.rs').write_text(s)
    for item in (repo.parent/'agent/oracle/adapter/transport.rs',repo.parent/'agent/values.lsrk',oracle/'activity_schema.rs'):
        shutil.copyfile(item,work/item.name)
    build('activity_schema')
    rustc('activity_schema','shapes',deps=('exact_plan','serde_json'))
    data=run(2,'shapes',['./shapes'])
    vectors('activity_schema/shapes',data)
    body='from "activity_schema.lsrk" import cli_state_schema, cli_shape_digest\n'
    for i,row in enumerate(data.splitlines()):
        root,table,encoded,want,digest=row.split('\t')
        words=list(map(int,table.split(',')))
        n=len(want)//2
        body+=f"""
pub fn test_cli_state_schema_{i}() -> bool:
	var plan: FixedArray[u32, {len(words)}]=fixed_new()
	var stack: FixedArray[u32, 512]=fixed_new()
	var rows: FixedArray[u32, 768]=fixed_new()
	var buf: FixedArray[u8, 2048]=fixed_new()
	var order: FixedArray[u32, 128]=fixed_new()
	var tmp: FixedArray[u32, 128]=fixed_new()
	var dst: FixedArray[u8, {n}]=fixed_new()
	var hex: FixedArray[u8, 64]=fixed_new()
	let text={literal(bytes.fromhex(encoded))}
"""
        for j,x in enumerate(words):
            if x: body+=f'\tplan[{j}]={x}\n'
        args=f'plan: plan.as_slice(), text:, ty: {root}, edit stack: stack.as_mut_slice(), edit rows: rows.as_mut_slice(), edit buf: buf.as_mut_slice(), edit order: order.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit dst: dst.as_mut_slice()'
        if i==0:
            for arg,small,status in [('stack.as_mut_slice()',3,-1),('rows.as_mut_slice()',5,-1),('buf.as_mut_slice()',1,-1),('dst.as_mut_slice()',n-1,-1),('plan.as_slice()',7,-2)]:
                case=args.replace(arg,arg+('.take(' if arg=='plan.as_slice()' else '.take_mut(')+str(small)+')')
                body+=f'\tif cli_state_schema({case})!={status}: return false\n'
        body+=f"""	if cli_state_schema({args})!={n}: return false
	if not dst.as_slice().eq_at(0,{literal(bytes.fromhex(want))}): return false
	if cli_shape_digest(schema: dst.as_slice(), edit dst: hex.as_mut_slice().take_mut(63))!=-1: return false
	if cli_shape_digest(schema: dst.as_slice(), edit dst: hex.as_mut_slice())!=64: return false
	return hex.as_slice().eq_at(0,b"{digest}")
"""
    replay('activity_schema',body+malformed())

def malformed():
    # Exactly two types, an array of numbers, no fields or names.
    args='plan: plan.as_slice(), text: b"", ty: 0, edit stack: stack.as_mut_slice(), edit rows: rows.as_mut_slice(), edit buf: buf.as_mut_slice(), edit order: order.as_mut_slice(), edit tmp: tmp.as_mut_slice(), edit dst: dst.as_mut_slice()'
    body="""
pub fn test_cli_schema_edges() -> bool:
	var plan: FixedArray[u32, 18]=fixed_new()
	var stack: FixedArray[u32, 64]=fixed_new()
	var rows: FixedArray[u32, 96]=fixed_new()
	var buf: FixedArray[u8, 192]=fixed_new()
	var order: FixedArray[u32, 16]=fixed_new()
	var tmp: FixedArray[u32, 16]=fixed_new()
	var dst: FixedArray[u8, 192]=fixed_new()
"""
    original=[8,8,18,18,18,18,18,18,5,1,0,0,0,0,0,0,0,0]
    for i,x in enumerate(original):
        if x: body+=f'\tplan[{i}]={x}\n'
    body+=f'\tif cli_state_schema({args})<=0: return false\n'
    for i,x in [(0,7),(1,7),(1,19),(2,19),(3,19),(7,17),(8,7),(9,2),(9,0),(10,1),(11,1)]:
        body+=f'\tplan[{i}]={x}\n\tif cli_state_schema({args})!=-2: return false\n\tplan[{i}]={original[i]}\n'
    body+='\tplan[9]=2\n'
    for n,status in [(7,-1),(8,-2)]:
        small=args.replace('stack.as_mut_slice()',f'stack.as_mut_slice().take_mut({n})')
        body+=f'\tif cli_state_schema({small})!={status}: return false\n'
    return body+'\treturn true\n'
