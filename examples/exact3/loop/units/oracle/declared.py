from pathlib import Path
import json
import struct
from budget import encode
import fixture


def helper(*names):
    return ''.join(Path('oracle','declared_'+name+'.rs').read_text()+'\n' for name in names)


def observe(code):
    a=code.index('fn undeclared(')
    b=code.index('\n    }',a)
    body=code[code.index('{',a)+1:b].strip()
    assert body.count('!prose(path)')==1
    assert body.count('self\n                .owner(path)')==1
    body=body.replace('self\n                .owner(path)', '''{
                looked = true;
                owner = self.owner(path);
                owner
            }''').replace('!prose(path)', '!{let r=prose(path); answer=Some(r); r}')
    return code[:code.index('{',a)]+'''{
        let mut looked=false;
        let mut owner=None;
        let mut answer=None;
        let result='''+body+''';
        lo_declared_log(self, path, looked, owner, answer, result);
        result'''+code[b:]


def instrument(dest):
    p=dest/'loop/src/units.rs'
    p.write_text(observe(p.read_text())+'\n'+helper('data','sample','log'))


def adapter(dest):
    p=dest/'loop/src/units.rs'
    fixture.intercept(p,'undeclared','lo_declared(self, path, prose)')
    p.write_text(p.read_text()+'\n'+helper('data','adapter'))


def generator(dest):
    p=dest/'loop/src/units.rs'
    p.write_text(p.read_text()+'\n'+helper('data','sample','adapter','compare'))


def vectors(paths):
    rows = sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=1
    calls=[]
    for line in rows:
        path,looked,owner,prose,keys,a,b,text,result=json.loads(line)
        width=max(width,len(keys))
        def byte(s):
            return encode((s or '').encode())
        def boolean(value):
            return str(bool(value)).lower()
        packed=encode(struct.pack('<'+'Q'*len(keys),*keys))
        args=f'path: {byte(path)}, text: {byte(text)}, owner: {byte(owner)}, raw: {packed}, a: {a}, b: {b}'
        args+=f', looked: {boolean(looked)}, found: {boolean(owner is not None)}, asked: {boolean(prose is not None)}, prose: {boolean(prose)}, expected: {boolean(result)}'
        calls.append(f'lo_declared_case({args})')
    header=f"""fn lo_declared_case(path,text,owner,raw: Slice[u8], a,b: u32, looked,found,asked,prose,expected: bool) -> bool:
	facets no_gc, fuel
	var data: FixedArray[u64, {width}]=fixed_new()
	let n=raw.len/8
	for i in 0..<n:
		data[i]=raw.read_u64_le(8*i)
	let keys=data.as_slice().take(n)
	let packages=keys.take(a)
	let sources=keys.take(b).tail(a)
	let paths=keys.tail(b)
	let action=lo_units_declared(reply: 0, yes: false, path:, owner:, packages:, sources:, paths:, text:)
	if not looked: return action==0 and not expected and not asked
	if action!=1: return false
	let next=lo_units_declared(reply: 1, yes: found, path:, owner:, packages:, sources:, paths:, text:)
	if not asked: return next==0 and not expected
	if next!=2: return false
	let result=lo_units_declared(reply: 2, yes: prose, path:, owner:, packages:, sources:, paths:, text:)
	if expected: return result==3
	return result==0
"""
    tests=[]
    assert rows
    for i in range(0,len(calls),16):
        tests.extend([f'pub fn test_lo_declared_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+16],1):
            tests.append(f'\tif not {call}: return {j}')
        tests.append('\treturn 0')
    return len(rows),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    source=''.join(Path(n+'.lsrk').read_text() for n in ('catalog','game_scope','timing_paths','declared'))
    changes={
        'timing': ('value: path, exact: true)!=0','value: path, exact: true)==0'),
        'partial': ('path.len-5,b".toml"', 'path.len-5,b".tomL"'),
        'file': ('lo_units_file(path:)!=0xffffffff: return 0','lo_units_file(path:)==0xffffffff: return 0'),
        'prose': ('if yes: return 0', 'if not yes: return 0'),
        'package': ('as_u32(key)==owner.len','as_u32(key)!=owner.len'),
        'source': ('as_u32(key)==path.len','as_u32(key)!=path.len'),
        'empty': ('if root.len==0: return 0','if root.len==0: return 2'),
        'dot': ('text: root, word: b"."','text: root, word: b"-"'),
        'under': ('and lo_units_under(path:, root:): return 0','and not lo_units_under(path:, root:): return 0'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/declared.js',path/'fault.wasm','oracle/declared.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/declared.js fault.wasm oracle/declared.jsonl',
                refused=rejected)
