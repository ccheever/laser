from pathlib import Path
import json
from budget import encode


def helper(*names):
    return ''.join(Path('oracle','limits_'+name+'.rs').read_text()+'\n' for name in names)


def region(code):
    a=code.index('        let selection_margin_ms = settings.selection_margin_ms')
    b=code.index('        let (mut units, copy_rows)',a)
    return a,b


def reference(code):
    a,b=region(code)
    return '''fn lo_limits_stock(settings:&Settings)->Result<(u64,crate::hourly::schedule::Pools),String>{
'''+code[a:b]+'''    Ok((selection_margin_ms,pools))
}
'''


def instrument(dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    a,b=region(code)
    p.write_text(code[:a]+'''        let result=lo_limits_stock(&settings);
        lo_limits_log(&settings,&result);
        let (selection_margin_ms,pools)=result?;
'''+code[b:]+'\n'+helper('data','sample','log')+reference(code))


def adapter(dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    a,b=region(code)
    p.write_text(code[:a]+'        let (selection_margin_ms,pools)=lo_limits_port(&settings)?;\n'+code[b:]+'\n'+helper('data','adapter'))


def generator(dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    p.write_text(code+'\n'+helper('data','sample','adapter','compare')+reference(code))


def vectors(paths):
    rows = sorted({line for p in paths for line in p.read_text().split('\n') if line})
    calls=[]
    for line in rows:
        (mask,sim,web,margin),limits,error=json.loads(line)
        s,b,p,t=limits or [0]*4
        args=f'present: {mask}, sim: {sim}, web: {web}, margin: {margin}, a: {s}, b: {b}, price: {p}, target: {t}, error: {encode((error or "").encode())}'
        calls.append(f'lo_limits_case({args})')
    header="""fn lo_limits_case(present: u32, sim,web,margin,a,b,price,target: u64, error: Slice[u8]) -> bool:
	facets no_gc, fuel
	var cells: FixedArray[u64, 4]=fixed_new()
	let code=lo_units_limits(present:, simulator: sim, browser: web, margin:, edit values: cells.as_mut_slice())
	if code==0:
		return error.len==0 and cells[0]==a and cells[1]==b and cells[2]==price and cells[3]==target
	var dst: FixedArray[u8, 64]=fixed_new()
	let n=lo_units_limit_message(code:, edit dst: dst.as_mut_slice().take_mut(error.len))
	return n!=0 and n==error.len and dst.as_slice().eq_at(0,error)
"""
    tests=[]
    assert rows
    for i in range(0,len(calls),16):
        tests.extend([f'pub fn test_lo_limits_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+16],1):
            tests.append(f'\tif not {call}: return {j}')
        tests.append('\treturn 0')
    return len(rows),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    source=Path('limits.lsrk').read_text()
    changes={
        'margin': ('price>30000','price>=30000'),
        'sim': ('if sim==0','if sim!=0'),
        'web': ('if web==0','if web!=0'),
        'defaults': ('defaults[4]', 'defaults[5]'),
        'present': ('present&2', 'present&1'),
        'price': ('u64=30000','u64=30001'),
        'message': ('simulator_limit must','simulator_limit Must'),
        'capacity': ('values.len<4','values.len<=4'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        values=run(['node','oracle/limits.js',path/'fault.wasm','oracle/limits.jsonl'],reject=True)
        assert 'AssertionError' in values,(label,values[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/limits.js fault.wasm oracle/limits.jsonl',
                refused=rejected)
