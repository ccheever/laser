"""Check each emitter with full output, exact fit and every shorter loan."""
import json

def quote(s):
    return 'b'+json.dumps(s)

def capacity(name):
    kinds='u8 u16 u32 f64 str enum:Kind idx:nodes opt:nodes range:nodes code bytes bool i32'.split()
    spec=dict(enums={'Kind':['yes','no']},formatVersion=7,
              opcodes=[dict(name='Fetch',operands=kinds[:7],format_extension='list_maxima')],
              stdlib=[dict(name='test',params=['number'],optional=['Number.MAX_VALUE'],returns='string')],
              tables=[dict(name='list_maxima',fields=[dict(name='x',codec='u8')],format_extension=True)])
    data=json.dumps(spec,separators=(',',':'))
    # Every refused write leaves the cursor at the beginning of the failed
    # chunk. Test the preceding chunk next. Single-byte writes step by one.
    tests=[]
    def exercise(fn, extra='', scratch=False, slot=False):
        args='s:, ends:, '+('edit tmp: tmp.as_mut_slice(), ' if scratch else '')
        args+='edit dst: dst.as_mut_slice().take_mut(limit), edit w:'+extra
        text=f'''pub fn test_plan_{name}_capacity_{len(tests)}() -> bool:
	facets no_gc, fuel
	var tape: FixedArray[u32,2048]=fixed_new()
	var tmp: FixedArray[u8,2048]=fixed_new()
	var dst: FixedArray[u8,16384]=fixed_new()
	let s={quote(data)}
	if not plan_schema_index(s:, edit ends: tape.as_mut_slice()): return false
	let ends=tape.as_slice()
	let tables=plan_schema_list(s:, ends:, key: b"tables")
	let ops=plan_schema_list(s:, ends:, key: b"opcodes")
	let std=plan_schema_list(s:, ends:, key: b"stdlib")
	let enums=plan_schema_list(s:, ends:, key: b"enums")
'''
        if slot:
            text+='''	let name=plan_schema_get(s:, ends:, obj: tables+1, key: b"name")
	let fields=plan_schema_get(s:, ends:, obj: tables+1, key: b"fields")
	for i in 0..<13:
		let field=plan_schema_nth(s:, ends:, arr: fields, i:)
		let v=plan_schema_slot(s:, ends:, name:, field:, i:)
'''
        loop=f'''	var limit: u32=16384
	var first=true
	while true:
		var w=PlanSchemaCursor(pos: 0, error: 0)
		let ok=plan_schema_{fn}({args})
		if first:
			if not ok or w.pos==0: return false
			first=false
		else if ok:
			return false
		if w.pos==0: break
		limit=w.pos-1
'''
        if slot:loop=''.join('\t'+l for l in loop.splitlines(True))
        tests.append(text+loop+'\treturn true\n')
    if name=='constants':
        exercise('constants',scratch=True)
        tests.append(f'''pub fn test_plan_short_hash_scratch() -> bool:
	facets no_gc, fuel
	let s={quote(data)}
	var tape: FixedArray[u32,2048]=fixed_new()
	var tmp: FixedArray[u8,2048]=fixed_new()
	var dst: FixedArray[u8,2048]=fixed_new()
	if not plan_schema_index(s:, edit ends: tape.as_mut_slice()): return false
	var w=PlanSchemaCursor(pos: 0, error: 0)
	let n=plan_schema_core_abi_message(s:, ends: tape.as_slice(), edit dst: tmp.as_mut_slice())
	if n==0: return false
	if plan_schema_constants(s:, ends: tape.as_slice(), edit tmp: tmp.as_mut_slice().take_mut(0), edit dst: dst.as_mut_slice(), edit w:): return false
	if w.pos!=0: return false
	w=PlanSchemaCursor(pos: 0, error: 0)
	return not plan_schema_constants(s:, ends: tape.as_slice(), edit tmp: tmp.as_mut_slice().take_mut(n), edit dst: dst.as_mut_slice(), edit w:)
''')
    if name=='typed': exercise('k_rows')
    if name=='rust':
        spec['header']=[dict(name='app',codec='string')]
        spec['tables'][0].update(name='nodes',fields=[dict(name='blob',codec='bytes')])
        data=json.dumps(spec,separators=(',',':'))
        exercise('rust_rows',', tables:')
        exercise('rust_plan',', tables:')
        tests.append(f'''pub fn test_plan_rust_lent_mutation() -> bool:
	facets no_gc, fuel
	let s={quote(data)}
	var tape: FixedArray[u32,2048]=fixed_new()
	var dst: FixedArray[u8,16384]=fixed_new()
	if not plan_schema_index(s:, edit ends: tape.as_mut_slice()): return false
	let tables=plan_schema_list(s:, ends: tape.as_slice(), key: b"tables")
	var w=PlanSchemaCursor(pos: 0, error: 0)
	if not plan_schema_rust_plan(s:, ends: tape.as_slice(), edit dst: dst.as_mut_slice(), edit w:, tables:): return false
	return base_find(s: dst.as_slice().take(w.pos), needle: b"self.nodes.to_mut()[i].blob", start: 0)>=0
''')
    if name=='vocab':
        spec['stdlib'][0]['locale']=True
        spec['stdlib'].append(dict(name='other',params=[],returns='string'))
        data=json.dumps(spec,separators=(',',':'))
        exercise('enum',', name: enums+1, arr: ends[enums+1]+1')
        exercise('enum',', name: s.len+1, arr: ops')
        exercise('stdlib_emit',', arr: std')
        spec['stdlib']=[]
        data=json.dumps(spec,separators=(',',':'))
        exercise('stdlib_emit',', arr: std')
        exercise('opcode_emit',', arr: ops')
    spec['tables'][0]['fields']=[dict(name='f'+str(i),codec=k) for i,k in enumerate(kinds)]
    data=json.dumps(spec,separators=(',',':'))
    if name=='typed':
        exercise('k_field',', v:, read: true',slot=True)
        exercise('k_field',', v:, read: false',slot=True)
    if name=='rust':
        exercise('field_type',', v:',slot=True)
        spec['tables'][0]['fields'].append(dict(name='more',codec='string'))
        data=json.dumps(spec,separators=(',',':'))
        exercise('field_type',', v: PlanSchemaSlot(name: 0, field: 0, codec: '+str(data.rindex('"string"'))+', i: 0)')
        exercise('project',', v:',slot=True)
    return '\n'.join(tests)
