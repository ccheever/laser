from pathlib import Path
import json
import struct
from budget import encode


def reference(src):
    start=src.index('            if sum > self.selection_margin_ms')
    path=src[start:src.index('            cases.push(',start)]
    start=src.index('        let everywhere =')
    prefix=src[start:src.index('        for (i, u)',start)]
    start=src.index('            if let Some(ms)',start)
    every=src[start:src.index('\n        }',start)]
    start=src.index('            if sum > self.selection_margin_ms',src.index('self.copy_costs('))
    copy=src[start:src.index('            cases.push(',start)]
    return '''impl Units {
    fn lo_path_reference(&self,path:&str,sum:u64,selected:&[usize])->Option<String> {
        let units=&mut selected.iter().copied();
        let mut path_errors=Vec::new();
'''+path+'''
        path_errors.pop().map(|(_,msg)|msg)
    }
    fn lo_copy_reference(&self,name:&str,sum:u64)->Option<String> {
        let mut errors=Vec::new();
'''+copy+'''
        errors.pop()
    }
}
fn lo_every_reference(u:&super::Unit,count:usize,coverage:usize)->Option<String> {
    struct Covered {coverage:[usize;1]}
    let active=Covered{coverage:[coverage]};
    let mut errors=Vec::new();
    let i=0;
'''+prefix+every+'''
    errors.pop()
}
'''


def helper(name):
    return Path('oracle','margin_'+name+'.rs').read_text()+'\n'


def instrument(tree,dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    original=(tree/'loop/src/units/budget.rs').read_text()
    ref=reference(original)
    start=code.index('            if sum > self.selection_margin_ms')
    end=code.index('            cases.push(',start)
    code=code[:start]+'''            let lo_input:Vec<usize>=units.collect();
            let units=&mut lo_input.iter().copied();
            let lo_start=path_errors.len();
'''+code[start:end]+'''            lo_margin_log(1,path,sum,self.selection_margin_ms,None,
                lo_input.iter().map(|&i| self.units[i].check.as_str()).collect(),
                path_errors.get(lo_start).map(|p| &p.1));
'''+code[end:]
    start=code.index('            if let Some(ms)',code.index('        let everywhere ='))
    end=code.index('\n        }',start)
    code=code[:start]+'''            let lo_start=errors.len();
'''+code[start:end]+'''
            lo_margin_log(0,&u.id,count as u64,active.coverage[i] as u64,u.measured_ms,vec![&u.check],errors.get(lo_start));'''+code[end:]
    start=code.index('            if sum > self.selection_margin_ms',code.index('self.copy_costs('))
    end=code.index('            cases.push(',start)
    code=code[:start]+'''            let lo_start=errors.len();
'''+code[start:end]+'''            lo_margin_log(2,name,sum,self.selection_margin_ms,None,vec![],errors.get(lo_start));
'''+code[end:]
    p.write_text(code+'\n'+ref+helper('log'))


def adapter(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    start=code.index('            if sum > self.selection_margin_ms')
    end=code.index('            cases.push(',start)
    code=code[:start]+'''            if let Some(message)=self.lo_margin(false,path,sum,units) {
                path_errors.push((path.to_owned(),message));
            }
'''+code[end:]
    start=code.index('        let everywhere =')
    end=code.index('        path_errors.sort_by',start)
    code=code[:start]+'''        for (i,u) in self.units.iter().enumerate() {
            count_selection!(self.work.steps(1));
            if let Some(message)=lo_every(u,count,active.coverage[i]) {
                errors.push(message);
            }
        }
'''+code[end:]
    start=code.index('            if sum > self.selection_margin_ms',code.index('self.copy_costs('))
    end=code.index('            cases.push(',start)
    code=code[:start]+'''            if let Some(message)=self.lo_margin(true,name,sum,&mut std::iter::empty()) {
                errors.push(message);
            }
'''+code[end:]
    p.write_text(code+'\n'+helper('adapter'))


def generator(tree,dest):
    p=dest/'loop/src/units/budget.rs'
    ref=reference((tree/'loop/src/units/budget.rs').read_text())
    p.write_text(p.read_text()+'\n'+ref+helper('adapter')+helper('compare'))


def vectors(paths):
    rows=sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=limit=1
    calls=[]
    for row in rows:
        kind,ident,x,y,ms,names,reason=json.loads(row)
        keys=[]
        data=b''
        for name in names:
            s=name.encode()
            keys.append((len(data)<<32)|len(s))
            data+=s
        out=(reason or '').encode()
        key_bytes=struct.pack('<'+'Q'*len(keys),*keys)
        limit=max(limit,len(out))
        width=max(width,len(keys))
        calls.append(f'lo_margin_case(kind: {kind}, label: {encode(ident.encode())}, x: {x}, y: {y}, present: {str(ms is not None).lower()}, ms: {ms or 0}, slots: {encode(key_bytes)}, text: {encode(data)}, expected: {encode(out)})')
    header=f"""fn lo_margin_case(kind: u32, label: Slice[u8], x, y: u64, present: bool, ms: u64, slots, text, expected: Slice[u8]) -> u32:
	facets no_gc, fuel
	var keys: FixedArray[u64, {width}]=fixed_new()
	var dst: FixedArray[u8, {limit}]=fixed_new()
	let n=slots.len/8
	for i in 0..<n:
		keys[i]=slots.read_u64_le(8*i)
	var result: u64=0
	if kind==0:
		result=lo_units_every(count: x, coverage: y, measured: present, ms:, id: label, check: text, edit dst: dst.as_mut_slice().take_mut(expected.len))
	else:
		result=lo_units_margin(copied: kind==2, sum: x, limit: y, path: label, keys: keys.as_slice().take(n), text:, edit dst: dst.as_mut_slice().take_mut(expected.len))
	if result!=as_u64(expected.len): return 1
	if not dst.as_slice().eq_at(0,expected): return 2
	return 0
"""
    tests=[]
    assert rows
    for i in range(0,len(calls),16):
        tests.extend([f'pub fn test_lo_margin_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+16],1):
            tests.append(f'\tif {call}!=0: return {j}')
        tests.append('\treturn 0')
    return len(rows),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    head,rest=Path('margin.lsrk').read_text().split('\n',1)
    source=head+'\n'+''.join(Path(n+'.lsrk').read_text() for n in ('diagnostic','escapes','resource_lines'))+rest
    changes={
        'all': ('coverage!=count', 'coverage==count'),
        'empty': ('if count==0 or', 'if count==1 or'),
        'measured': ('ms<=3000:', 'ms<3000:'),
        'margin': ('if sum<=limit:', 'if sum<limit:'),
        'copy': ('if copied:', 'if not copied:'),
        'checks': ('if i!=0:', 'if i==0:'),
        'reason': ('split its blocking subset','omit its blocking subset'),
        'units': ('ms; units: [','ms; checks: ['),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/margin.js',path/'fault.wasm','oracle/margin.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/margin.js fault.wasm oracle/margin.jsonl',
                refused=rejected)
