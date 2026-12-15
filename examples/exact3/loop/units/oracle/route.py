from pathlib import Path
import json
import struct
from budget import encode


def reference(tree):
    text=(tree/'loop/src/units/table_checks.rs').read_text()
    constants=text[text.index('const WORKSPACE_CONTROLS'):text.index('const BLOCKING_SCRIPTS')]
    a=text.index('            let game = ||')
    b=text.index('        })\n        .flat_map',a)
    expr=text[a:b].replace('let game =','let mut game =').replace('unit\n                    .paths','row\n                    .paths')
    expr=expr[:expr.index('let package =')]+"""let package=row.package.as_deref();
                """+expr[expr.index('let mut inputs ='):]
    expr=expr.replace('unit.check.as_str()', '0').replace('unit.prepare.as_deref()', 'row.prepare.then_some(1)')
    expr=expr.replace('scope.command(command)','callback(2+command)')
    expr=expr.replace('bun_files(root, units, unit, command)','callback(4+command)')
    expr=expr.replace('unit.gate() && exempt == (unit.source.is_some()', 'row.gate && row.exempt == (row.source')
    assert 'unit' not in expr
    return 'fn lo_route_stock(row:&LoRow,mut callback:impl FnMut(u32)->bool) -> bool {\n'+constants+expr+'}\n'


def helper(name):
    return Path('oracle','route_'+name+'.rs').read_text()+'\n'


def instrument(tree,dest):
    p=dest/'loop/src/units/table_checks.rs'
    s=p.read_text()
    a=s.index('            let game = ||')
    b=s.index('        })\n        .flat_map',a)
    body=s[a:b].replace('let game = ||', 'let mut calls=Vec::new();\n            let mut game = ||')
    for start,call in [(2,'scope.command(command)'),(4,'bun_files(root, units, unit, command)')]:
        old='commands().all(|command| '+call+')'
        assert body.count(old)==1
        body=body.replace(old, 'commands().enumerate().all(|(i,command)| {let ok='+call+'; calls.push(('+str(start)+'+i as u32,ok));ok})')
    body=body.replace('unit.gate() && exempt ==', 'let gate=unit.gate();\n            let result=gate && exempt ==')
    body=body.rstrip()+''';
            let package=unit.package.as_deref().map(|name|units.packages.get(name).map_or("",|p|p.directory.as_str()));
            lo_route_log(gate,unit.source.is_some(),exempt,unit.prepare.is_some(),&unit.paths,package,&calls,result);
            result
'''
    p.write_text(s[:a]+body+s[b:]+'\n'+reference(tree)+helper('sample')+helper('log'))


def adapter(dest):
    p=dest/'loop/src/units/table_checks.rs'
    s=p.read_text()
    a=s.index('            let game = ||')
    b=s.index('        })\n        .flat_map',a)
    body='''            let empty=String::new();
            let package=unit.package.as_ref().map(|name|units.packages.get(name).map_or(&empty,|p|&p.directory));
            lo_route(unit.gate(),unit.source.is_some(),exempt,unit.prepare.is_some(),&unit.paths,package,|code| {
                match code {
                    2=>scope.command(&unit.check),
                    3=>scope.command(unit.prepare.as_ref().unwrap()),
                    4=>bun_files(root,units,unit,&unit.check),
                    5=>bun_files(root,units,unit,unit.prepare.as_ref().unwrap()),
                    _=>unreachable!(),
                }
            })
'''
    p.write_text(s[:a]+body+s[b:]+'\n'+helper('adapter'))


def generator(tree,dest):
    p=dest/'loop/src/units/table_checks.rs'
    p.write_text(p.read_text()+'\n'+reference(tree)+helper('sample')+helper('adapter')+helper('compare'))


def vectors(paths):
    rows=sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=1
    calls=[]
    for row in rows:
        gate,source,exempt,prepare,paths,pkg,replies,answer=json.loads(row)
        keys=[]
        data=b''
        for path in paths+([] if pkg is None else [pkg]):
            encoded=path.encode()
            keys.append((len(data)<<32)|len(encoded))
            data+=encoded
        width=max(width,len(keys))
        packed=struct.pack('<'+'Q'*len(keys),*keys)
        status=sum(int(v)<<i for i,v in enumerate((gate,source,exempt,prepare,pkg is not None)))
        tape=bytes([n+(0 if ok else 8) for n,ok in replies]+[int(answer)])
        calls.append(f'lo_route_case(values: {encode(packed)}, text: {encode(data)}, status: {status}, replies: {encode(tape)})')
    header=f"""fn lo_route_case(values, text: Slice[u8], status: u32, replies: Slice[u8]) -> u32:
	facets no_gc, fuel
	var keys: FixedArray[u64, {width}]=fixed_new()
	let n=values.len/8
	for i in 0..<n:
		keys[i]=values.read_u64_le(i*8)
	var action: u32=0
	for i in 0..<replies.len:
		let code=lo_units_route(action:, gate: (status&1)!=0, source: (status&2)!=0, exempt: (status&4)!=0, preparing: (status&8)!=0, package: (status&16)!=0, keys: keys.as_slice().take(n), text:)
		if code!=as_u32(replies[i]&7): return i+1
		action=code
		if replies[i]>=8: action=1
	return 0
"""
    tests=[]
    assert rows
    for i in range(0,len(calls),16):
        tests.extend([f'pub fn test_lo_route_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+16],1):
            tests.append(f'\tif {call}!=0: return {j}')
        tests.append('\treturn 0')
    return len(rows),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    prefix=''.join(Path(n+'.lsrk').read_text() for n in ('catalog','game_scope'))
    source=Path('route.lsrk').read_text()
    changes={
        'toolchain': ('word: b"rust-toolchain.toml"', 'word: b"rust-toolchain.txt"'),
        'controls': ('word: b"package.json"', 'word: b"package.jsn"'),
        'empty': ('var any=false','var any=true'),
        'package': ('package and i+1==keys.len','package and i==keys.len'),
        'gate': ('if not gate: return 0', 'if gate: return 0'),
        'source': ('if source and lo_units_game_inputs(', 'if not source and lo_units_game_inputs('),
        'scope': ('if preparing: return 3','if preparing: return 4'),
        'bun': ('action==4 and preparing: return 5', 'action==4 and preparing: return 4'),
        'exempt': ('if exempt: return 1', 'if not exempt: return 1'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(prefix+source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/route.js',path/'fault.wasm','oracle/route.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/route.js fault.wasm oracle/route.jsonl',
                refused=rejected)
