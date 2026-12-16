import json
from pathlib import Path

def literal(data):
    if isinstance(data,str):
        data=data.encode()
    return 'b"' + ''.join(chr(x) if 32 <= x < 127 and x not in (34,92)
                          else f'\\x{x:02x}' for x in data) + '"'


def cases(vectors, products):
    tests = []

    def expect(name, params, value, extra=''):
        n = len(value.encode() if isinstance(value,str) else value)
        prefix=params+', ' if params else ''
        call=f'{name}({prefix}edit dst: buf.as_mut_slice().take_mut({n}))'
        tests.append(f'''pub fn test_at_canvas_{len(tests)}() -> bool:
	var buf: FixedArray[u8, {n+1}]=fixed_new()
{extra}	let n={call}
	let data=buf.as_slice()
	return n=={n} and data.eq_at(0,{literal(value)}) and data[{n}]==0
''')

    for name, raw, expected in vectors:
        if name=='commands':
            expect('at_recorded_canvas_commands',f's: {literal(raw)}',expected)
        else:
            expect('at_canvas_header','',expected)

    for nodes,names,error,handlers,events,answers,tags,mask in products['plans']:
        expect('at_recorded_canvas_check_plan',f'rows: {literal(nodes)}, names: {literal(names)}',error)
        tests.append(f'''pub fn test_at_canvas_{len(tests)}() -> bool:
	return at_canvas_configuration(nodes: {literal(handlers)}, events: {literal(events)}, providers: {literal(answers)}, tags: {literal(tags)})=={mask}
''')
    for mask, header, swift, inputs, defines, recipe, flags, args in products['flags']:
        bits=f'bits: {mask}'
        expect('at_canvas_clock',bits+', swift: false',header)
        expect('at_canvas_clock',bits+', swift: true',swift)
        expect('at_canvas_inputs',bits,inputs)
        expect('at_canvas_defines',bits,defines)
        expect('at_canvas_flags',bits+', recipe: '+literal(recipe),flags)
        expect('at_canvas_args',r'command: b"build\x00--message-format=json-render-diagnostics", target: b"target", directory: b"output", manifest: b"manifest", flags: '+literal(flags),'+'+args)
    for stream,manifest,answer in products['archives']:
        expect('at_canvas_archive',f'output: {literal(stream)}, manifest: {literal(manifest)}, edit scratch: scratch.as_mut_slice()',answer,
               f'\tvar scratch: FixedArray[u8, {max(1,len(stream.encode()))}]=fixed_new()\n')
    for calls,undrawn,name,expected,link in json.loads(Path('oracle/shims.json').read_text()):
        args = 'data: '+literal(bytes.fromhex(name))+r', package: b"data-unit", apple: b"project root/apple", development: b"project root/apple/development", api: b"project root/engine/api", patches: b"[patch.crates-io]\n", calls: '+calls
        expect('at_canvas_shim',args,bytes.fromhex(expected))
        expect('at_canvas_link','source: b"App::new()", undrawn: '+undrawn,bytes.fromhex(link))
    return '\n'.join(tests)
