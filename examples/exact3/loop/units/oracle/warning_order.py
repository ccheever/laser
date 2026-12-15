from pathlib import Path
import json
import struct
from budget import encode


def helper(*names):
    return ''.join(Path('oracle','warning_order_'+name+'.rs').read_text()+'\n' for name in names)


def region(s):
    a=s.index('        path_errors.sort_by')
    b=s.index('\n',s.index('        errors.extend(path_errors.',a))
    return a,b


def reference(s):
    a,b=region(s)
    return '''fn lo_stock_messages(mut path_errors:Vec<(String,String)>)->Vec<String>{
        let mut errors=Vec::new();
'''+s[a:b]+'''
        errors
}
'''


def instrument(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    a,b=region(code)
    p.write_text(code[:a]+'        lo_warning_log(&path_errors);\n'+code[a:]+'\n'+reference(code)+helper('data','sample','log'))


def adapter(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    a,b=region(code)
    p.write_text(code[:a]+'        errors.extend(lo_warning_order(path_errors));'+code[b:]+'\n'+helper('data','adapter'))


def generator(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    p.write_text(code+'\n'+reference(code)+helper('data','sample','adapter','compare'))


def vectors(paths):
    lines=sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=1
    calls=[]
    def pack(seq):
        return encode(struct.pack('<'+'Q'*len(seq),*seq))
    for line in lines:
        keys,text,expected=json.loads(line)
        width=max(width,len(keys))
        calls.append(f'lo_warning_case(words: {pack(keys)}, text: {encode(text.encode())}, expected: {pack(expected)})')
    header=f"""fn lo_warning_case(words, text, expected: Slice[u8]) -> u32:
	facets no_gc, fuel
	var data: FixedArray[u64, {width}]=fixed_new()
	var actual: FixedArray[u64, {2*width}]=fixed_new()
	let n=words.len/8
	for i in 0..<n:
		data[i]=words.read_u64_le(i*8)
	let keys=data.as_slice().take(n)
	let size=2*n
	if n!=0:
		let short=lo_units_warning_order(keys:, text:, edit cells: actual.as_mut_slice().take_mut(size-1))
		if short!=as_u64(size): return 1
	let exact=lo_units_warning_order(keys:, text:, edit cells: actual.as_mut_slice().take_mut(size))
	if exact!=as_u64(size): return 2
	for i in 0..<n:
		if actual[i]!=expected.read_u64_le(i*8): return 3
	return 0
"""
    tests=[]
    assert lines
    for i in range(0,len(calls),8):
        tests.extend([f'pub fn test_lo_warning_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+8],1):
            tests.append(f'\tif {call}!=0: return {j}')
        tests.append('\treturn 0')
    return len(lines),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    source=''.join(Path(n+'.lsrk').read_text() for n in ('catalog','budget','warning_order'))
    changes={
        'width': ('let size=2*as_u64(n)','let size=3*as_u64(n)'),
        'start': ('var width: u32=1\n\tvar src', 'var width: u32=2\n\tvar src'),
        'stable': ('b: right)!=2','b: right)==0'),
        'order': ('b: right)!=2','b: right)!=0'),
        'copy': ('if src!=0','if src==0'),
        'short': ('if size>as_u64(cells.len)', 'if size>=as_u64(cells.len)'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/warning_order.js',path/'fault.wasm','oracle/warning_order.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/warning_order.js fault.wasm oracle/warning_order.jsonl',
                refused=rejected)
