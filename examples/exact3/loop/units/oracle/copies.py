from pathlib import Path
import json
import struct
from budget import encode


def helper(*names):
    return ''.join(Path('oracle','copies_'+name+'.rs').read_text()+'\n' for name in names)


def instrument(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    assert code.count('fn copy_costs(')==1
    code=code.replace('fn copy_costs(', 'fn lo_stock_copies(')
    p.write_text(code+'\n'+helper('data','sample','log'))


def adapter(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    a=code.index('    fn copy_costs(')
    b=code.index('\n    }',a)+6
    p.write_text(code[:a]+code[b:].replace('self.copy_costs(', 'self.lo_copy_port(')+'\n'+helper('data','adapter'))


def generator(dest):
    p=dest/'loop/src/units/budget.rs'
    p.write_text(p.read_text()+'\n'+helper('data','sample','adapter','compare'))


def vectors(paths):
    lines=sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=limit=capacity=1
    calls=[]
    def pack(seq):
        return encode(struct.pack('<'+'Q'*len(seq),*seq))
    for line in lines:
        rows,keys,items,text,steps,visits=json.loads(line)
        words=rows+keys+items
        width=max(width,len(words))
        limit=max(limit,2+len(keys)+2*(len(items)//5))
        capacity=max(capacity,1+8*(len(rows)//5))
        args=f'count: {len(rows)//5}, words: {pack(words)}, text: {encode(text.encode())}, steps: {steps}, visits: {pack(visits)}'
        calls.append(f'lo_copy_case({args})')
    header=f"""fn lo_copy_case(count: u32, words, text: Slice[u8], steps: u64, visits: Slice[u8]) -> u32:
	facets no_gc, fuel
	var data: FixedArray[u64, {width}]=fixed_new()
	var actual: FixedArray[u64, {limit}]=fixed_new()
	var active: FixedArray[u64, {capacity}]=fixed_new()
	let n=words.len/8
	for i in 0..<n:
		data[i]=words.read_u64_le(i*8)
	let rows=data.as_slice().take(5*count)
	let units=data.as_slice().tail(5*count).take(4*count)
	let declarations=data.as_slice().take(n).tail(9*count)
	let base=2+2*count+2*(declarations.len/5)
	let size=base+2*count
	let small=lo_units_copies(rows:, units:, declarations:, text:, checked: true, edit cells: actual.as_mut_slice().take_mut(size-1), edit state: active.as_mut_slice())
	if small!=1: return 1
	let exact=lo_units_copies(rows:, units:, declarations:, text:, checked: true, edit cells: actual.as_mut_slice().take_mut(size), edit state: active.as_mut_slice().take_mut(1+8*count))
	if exact!=0: return 2
	if actual[0]!=steps or actual[1]!=as_u64(visits.len/16): return 3
	for i in 0..<visits.len/8:
		if actual[i+base]!=visits.read_u64_le(i*8): return 4
	return 0
"""
    tests=[]
    assert lines
    for i in range(0,len(calls),8):
        tests.extend([f'pub fn test_lo_copies_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+8],1):
            tests.append(f'\tif {call}!=0: return {j}')
        tests.append('\treturn 0')
    return len(lines),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    source=''.join(Path(n+'.lsrk').read_text() for n in ('catalog','budget','copy_keys','copies'))
    changes={
        'gate': ('units[4*r+3]==2','units[4*r+3]==1'),
        'check': ('b: signature[0])==1','b: signature[0])!=1'),
        'package': ('b: signature[1])==1','b: signature[1])!=1'),
        'prepare': ('b: signature[2])==1','b: signature[2])!=1'),
        'whole': ('if (flags&4)!=0','if (flags&4)==0'),
        'ancestor': ('if text[start+i]==46','if text[start+i]==47'),
        'prefix': ('word: b"copied/"', 'word: b"copieD/"'),
        'steps': ('cells[0]=as_u64(n)+as_u64(m)','cells[0]=as_u64(n)'),
        'sum': ('cells[at+1]=state[0]','cells[at+1]=0'),
        'prefix_overflow': ('if result!=0: return result\n\treturn lo_units_ancestor', 'if false: return result\n\treturn lo_units_ancestor'),
        'reader_overflow': ('if status!=0: return status\n\treturn 0\n\n// First the full', 'if false: return status\n\treturn 0\n\n// First the full'),
        'copy_overflow': ('if status!=0: return status\n\t\t\t\tif turn==0:', 'if false: return status\n\t\t\t\tif turn==0:'),
        'source_length': ('if as_u32(file)>=id.len: return 4', 'if as_u32(file)>id.len: return 4'),
        'nested_error': ('if status!=0: return status\n\t\t\tcells[0]+=1','if false: return status\n\t\t\tcells[0]+=1'),
        'error': ('if as_u32(file)>=id.len: return 4','if as_u32(file)>=id.len: return 1'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/copies.js',path/'fault.wasm','oracle/copies.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/copies.js fault.wasm oracle/copies.jsonl',
                refused=rejected)
