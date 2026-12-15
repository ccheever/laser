from pathlib import Path
import json
import struct
from budget import encode
import fixture


def reference(tree):
    text=(tree/'loop/src/units/game_scope.rs').read_text()
    start=text.index('    fn step(&self')
    stop=text.index('        let manifests =',start)
    return '''struct LoDecision(std::cell::Cell<Option<usize>>);
impl LoDecision {
'''+text[start:stop]+'''        self.0.set(Some(args.len()));
        true
    }
}
fn lo_reference(step:&Step) -> u64 {
    let scope=LoDecision(std::cell::Cell::new(None));
    let answer=scope.step(step);
    lo_tag(scope.0.get(),answer)
}
'''


def helper(name):
    return Path('oracle','scope_'+name+'.rs').read_text()+'\n'


def instrument(tree,dest):
    p=dest/'loop/src/units/game_scope.rs'
    fixture.intercept(p,'step','''
        LO_CARGO.with(|c|c.set(None));
        let result=self.stock_step(step);
        LO_CARGO.with(|c|lo_scope_log(step,lo_tag(c.get(),result)));
        result''')
    s=p.read_text()
    start=s.index('        let manifests =',s.index('    fn cargo(&self'))
    p.write_text(s[:start]+'        LO_CARGO.with(|c|c.set(Some(args.len())));\n'+s[start:]+'\n'+
                 reference(tree)+helper('sample')+helper('log'))


def adapter(dest):
    p=dest/'loop/src/units/game_scope.rs'
    s=p.read_text()
    start=s.index('    fn step(&self')
    end=s.index('        let manifests =',start)
    p.write_text(s[:start]+'''    fn step(&self, step:&Step) -> bool {
        let reply=lo_scope_step(step);
        match reply as u32 {
            0=>false, 1=>true,
            2=>{
                let args:Vec<_>=step.words[2..2+(reply>>32) as usize].iter().map(String::as_str).collect();
                self.cargo(&args)
            }
            _=>panic!("invalid K step tag"),
        }
    }

    fn cargo(&self, args:&[&str]) -> bool {
'''+s[end:]+'\n'+helper('adapter'))


def generator(tree,dest):
    p=dest/'loop/src/units/game_scope.rs'
    p.write_text(p.read_text()+'\n'+reference(tree)+helper('sample')+helper('adapter')+helper('compare'))


def vectors(paths):
    rows=sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=1
    calls=[]
    for row in rows:
        assigns,words,expected=json.loads(row)
        keys=[]
        data=b''
        for word in assigns+words:
            encoded=word.encode()
            keys.append((len(data)<<32)|len(encoded))
            data+=encoded
        width=max(width,len(keys))
        packed=struct.pack('<'+'Q'*len(keys),*keys)
        calls.append(f'lo_scope_case(values: {encode(packed)}, text: {encode(data)}, split: {len(assigns)})!={expected}')
    header=f"""fn lo_scope_case(values, text: Slice[u8], split: u32) -> u64:
	facets no_gc, fuel
	var keys: FixedArray[u64, {width}]=fixed_new()
	let n=values.len/8
	for i in 0..<n:
		keys[i]=values.read_u64_le(i*8)
	let data=keys.as_slice().take(n)
	return lo_units_game_step(assignments: data.take(split), words: data.tail(split), text:)
"""
    tests=[]
    assert rows
    for i in range(0,len(calls),16):
        tests.extend([f'pub fn test_lo_scope_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+16],1):
            tests.append(f'\tif {call}: return {j}')
        tests.append('\treturn 0')
    return len(rows),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    source=''.join(Path(n+'.lsrk').read_text() for n in ('catalog','game_scope','table_checks'))
    commands=Path('command.lsrk').read_text()
    source+=commands[commands.index('fn lo_units_numeric'):commands.index('fn lo_units_tokens')]
    source+=Path('scope.lsrk').read_text()
    changes={
        'profile': ('b"CARGO_PROFILE_DEV_DEBUG"','b"CARGO_PROFILE_DEV_DEBUX"'),
        'build': ('name: b"build"', 'name: b"built"'),
        'separator': ('end=i\n', 'end=i+1\n'),
        'package': ('c==112:', 'c==113:'),
        'short': ('c==106 or c==70', 'c==105 or c==70'),
        'bun': ('if words.len==0: return false', 'if words.len==0: return true'),
        'literal': ('if not lo_units_literal(word: file)', 'if lo_units_literal(word: file)'),
        'python': ('name: b"--prepare"', 'name: b"--prepareX"'),
        'program': ('name: b"c++"', 'name: b"cc"'),
        'pins': ('arena_pins_wasm.wasm', 'arena_pins.wasm'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/scope.js',path/'fault.wasm','oracle/scope.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/scope.js fault.wasm oracle/scope.jsonl',
                refused=rejected)
