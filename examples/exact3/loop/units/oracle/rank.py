"""Instrument the original ranking block and drive its K counterpart."""
from pathlib import Path
import json
import struct
from budget import encode


def reference(src):
    start=src.index('        let count = cases.len();')
    end=src.index('        let wide_ms =',start)
    return ('fn lo_reference(mut cases: LoCases) -> (LoCases,f64) {\n'+
            src[start:end]+'        (cases,median_ms)\n}\n')


def helper(name):
    return Path('oracle',name+'.rs').read_text()+'\n'


def instrument(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    start=code.index('        let count = cases.len();')
    end=code.index('        let wide_ms =',start)
    p.write_text(code[:start]+'        let lo_inputs = cases.clone();\n'+code[start:end]+
                 '        lo_rank_log(&lo_inputs, median_ms, &cases);\n'+code[end:]+'\n'+
                 helper('rank_data')+reference(code)+helper('rank_log'))


def adapter(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    start=code.index('        let median_ms = if count == 0')
    end=code.index('        let wide_ms =',start)
    p.write_text(code[:start]+'        let (cases,median_ms) = lo_rank(&cases);\n'+code[end:]+
                 '\n'+helper('rank_data')+helper('rank_adapter'))


def vectors(paths):
    lines=sorted({s for p in paths for s in p.read_text().splitlines()})
    calls=[]
    size=1
    for line in lines:
        rows,text,median,ids=map(json.loads,line.split('\t'))
        size=max(size,len(rows))
        packed=struct.pack('<'+'Q'*len(rows),*rows)
        output=struct.pack('<Q'+'I'*len(ids),median,*ids)
        calls.append(f'''pub fn test_lo_rank_{len(calls)}() -> u32:
\tfacets no_gc, fuel
\treturn lo_rank_case(packed: {encode(packed)}, text: {encode(bytes(text))}, output: {encode(output)})
''')
    assert lines
    header=f"""fn lo_rank_case(packed, text, output: Slice[u8]) -> u32:
	facets no_gc, fuel
	var data: FixedArray[u64, {size}]=fixed_new()
	var results: FixedArray[u64, {size//2+2}]=fixed_new()
	let n=packed.len/8
	for i in 0..<n:
		data[i]=packed.read_u64_le(i*8)
	let rows=data.as_slice().take(n)
	let short=lo_units_rank(rows:, text:, checked: true, edit cells: results.as_mut_slice().take_mut(1+n/2))
	if short!=1: return 6
	let status=lo_units_rank(rows:, text:, checked: true, edit cells: results.as_mut_slice().take_mut(2+n/2))
	if status!=0: return 1
	let count=(output.len-8)/4
	if results[0]!=as_u64(count): return 2
	if results[1]!=output.read_u64_le(0): return 3
	for i in 0..<count:
		let a=as_u32(results[2+i])*2
		let b=output.read_u32_le(8+i*4)*2
		if rows[a+1]!=rows[b+1]: return 4
		if lo_units_span_cmp(text:, a: rows[a], b: rows[b])!=1: return 5
	return 0
"""
    return len(lines),header+'\n'.join(calls)


def generator(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    p.write_text(code+'\n'+helper('rank_data')+reference(code)+helper('rank_adapter')+
                 helper('rank_compare'))


def faults(run,laser,path,source):
    changes={
        'path_tie':('b: rows[j])==0','b: rows[j])==2'),
        'descending':('rows[i+1]>rows[j+1]','rows[i+1]<rows[j+1]'),
        'median':('let half=n-1-mid','let half=mid'),
        'rounding':('(sum>>1)|(sum&1)','sum>>1'),
        'overflow':('checked and sum<first','checked and sum>first'),
        'limit':('take=5','take=4'),
        'retry':('cells.len<n+2','cells.len<=n+2'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/rank.js',path/'fault.wasm','oracle/rank.tsv'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/rank.js fault.wasm oracle/rank.tsv',
                refused=rejected)
