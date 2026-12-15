"""Reduced schemas for every rejection family in the build-script replay."""
import json
from validate import cases, ACCEPTED

def validation_cases():
    fields=[dict(name='kind',codec='enum:A'),dict(name='x',codec='u16')]
    schema=dict(formatVersion=7,header=[dict(name='name',codec='string'),dict(name='id',codec='opt:nodes')],
        tables=[dict(name='bindings',fields=fields),dict(name='nodes',fields=fields),
                dict(name='base',fields=fields),
                dict(name='list_maxima',fields=fields,format_extension=True),
                dict(name='resource_pages',fields=fields,format_extension=True,paginated_extension=True)],
        enums={'A':['x']},opcodes=[dict(name='Foo',operands=[]),dict(name='Bar',operands=[]),
                dict(name='Tail',operands=[],format_extension='resource_pages')],
        stdlib=[dict(name='F',params=['string'],returns='string'),
                dict(name='G',params=['"x"'],optional=['""'],returns='number')])
    lines=[]
    for label,s in cases(schema):
        if label in ('table_count','max_tables','opcode_count','stdlib_count','enum_length'):
            continue
        src=json.dumps(json.dumps(s,separators=(',',':')))
        group=5
        if label in ACCEPTED:group=1
        elif label in ('version','shape'):group=3
        elif label.startswith('header') or label=='bad_header_name':group=6
        elif label in ('empty_enum','dup_enum','private_type','private_empty'):group=7
        elif label.startswith(('op_','operand_','duplicate_op')):group=8
        elif label.startswith(('invalid_digits','nonfinal_range','dup_std','return_','locale_','optional_','too_many','default_','empty_default','param_','number_default')):group=9
        lines.append(f'pub fn test_plan_validation_{len(lines)}() -> bool:\n\tfacets no_gc, fuel\n\treturn plan_schema_status(input: b{src}, mode: 0)==-{group}\n')
    lines.append(r'''
pub fn test_plan_integer_types() -> bool:
	facets no_gc, fuel
	if plan_schema_uint(s: b"", start: 0, stop: 0)!=4294967296: return false
	if plan_schema_uint(s: b"4294967297", start: 0, stop: 10)!=4294967296: return false
	if plan_schema_uint(s: b"12x", start: 0, stop: 3)!=4294967296: return false
	if plan_schema_uint(s: b"+4294967295", start: 0, stop: 11)!=4294967295: return false
	if plan_schema_choice(s: b"0..=1", a: 0, b: 5, last: false): return false
	if not plan_schema_choice(s: b"0..=1", a: 0, b: 5, last: true): return false
	var ends: FixedArray[u32,4]=fixed_new()
	if not plan_schema_index(s: b"[]", edit ends: ends.as_mut_slice()): return false
	return plan_schema_fields(s: b"[]", ends: ends.as_slice(), fields: 0, header: true)
''')
    import copy
    def limit(s,expected):
        src=json.dumps(json.dumps(s,separators=(',',':')))
        lines.append(f'''pub fn test_plan_limit_{len(lines)}() -> bool:
	facets no_gc, fuel
	var tape: FixedArray[u32,16384]=fixed_new()
	let s=b{src}
	if not plan_schema_index(s:, edit ends: tape.as_mut_slice()): return false
	return plan_schema_validate(s:, ends: tape.as_slice())=={expected}
''')
    for count in (128,129):
        tables=schema['tables']+[dict(schema['tables'][-1],name='e'+str(i),fields=[]) for i in range(count-len(schema['tables']))]
        limit(dict(schema,tables=tables),0 if count==128 else 5)
    limit(dict(schema,enums={'A':[str(i) for i in range(255)]}),0)
    limit(dict(schema,enums={'A':[str(i) for i in range(256)]}),7)
    limit(dict(schema,opcodes=[dict(name=str(i),operands=[]) for i in range(256)]),8)
    limit(dict(schema,opcodes=[dict(name=str(i),operands=[]) for i in range(255)]),0)
    for count in (255,256):
        limit(dict(schema,stdlib=[dict(name=str(i),params=[],returns='bool') for i in range(count)]),0 if count==255 else 9)
    limit(dict(schema,stdlib=[dict(name='F',params=None,returns='bool')]),9)
    limit(dict(schema,stdlib=[dict(name='F',params=['"a b"'],returns='bool')]),0)
    limit(dict(schema,opcodes=[dict(name='F',operands=[],format_extension=42)]),8)
    bad=copy.deepcopy(schema)
    bad['tables'][0]['paginated_extension']=1
    limit(bad,5)
    return '\n'.join(lines)
