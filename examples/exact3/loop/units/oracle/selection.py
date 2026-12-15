from pathlib import Path
import json
import struct
from budget import encode
import fixture


def helper(*names):
    return ''.join(Path('oracle','selection_'+name+'.rs').read_text()+'\n' for name in names)


def region(code):
    a=code.index('    pub(crate) fn select(')
    b=code.index('\n    }',a)
    return code.index('{',a)+1,b


def observe(code,sample):
    a,b=region(code)
    body=code[a:b]
    start="""        let (_,_,_,mut text)=lo_selection_inputs(&self.units,changed,controls);
        let mut trace:Vec<LoSelectionCall>=Vec::new();
        let indices:BTreeMap<&str,usize>=changed.iter().enumerate().map(|(i,p)|(p.as_str(),i)).collect();
"""
    substitutions={
        'self.owner(path)':'''{
                    let value=self.owner(path);
                    let packed=value.map_or(u64::MAX,|s|lo_selection_span(&mut text,s));
                    trace.push((1,indices[path.as_str()],0,packed,Vec::new()));
                    value
                }''',
        'self.undeclared(p, &prose)':'''{
                    let answer=self.undeclared(p, &prose);
                    trace.push((2,indices[p.as_str()],0,answer as u64,Vec::new()));
                    answer
                }''',
        'self.reads(unit, c, None).is_some()':'''{
                        let answer=self.reads(unit, c, None).is_some();
                        trace.push((3,indices[c.as_str()],index,answer as u64,Vec::new()));
                        answer
                    }''',
        'self.closure(package)':'''{
                    let rows=self.closure(package);
                    let names=rows.iter().map(|v|lo_selection_span(&mut text,v)).collect();
                    trace.push((4,0,index,0,names));
                    rows
                }''',
    }
    for old,new in substitutions.items():
        assert body.count(old)==1,old
        body=body.replace(old,new)
    a=body.rindex('\n        selection')
    body=start+body[:a]
    if not sample:
        return body+'''
        lo_selection_log(&self.units,changed,controls,all,&trace,&text,&selection);
        selection'''
    return ("""fn lo_selection_reference(case:&LoSelectionFixture)->(Selection,Vec<LoSelectionCall>,String) {
        let changed=&case.paths;
        let controls=Some(&case.hits);
        let all=case.all;
"""+body+"""
        (selection,trace,text)
}
""").replace('self.units','case.units').replace('self.owner(path)','case.owners.get(path).map(String::as_str)').replace('self.undeclared(p, &prose)','case.undeclared.contains(*p)').replace('self.reads(unit, c, None).is_some()','case.reads[index].contains(c)').replace('self.closure(package)','&case.dependencies[package]')


def instrument(tree,dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    a,b=region(code)
    p.write_text(code[:a]+'\n'+observe(code,False)+code[b:]+'\n'+helper('data','sample','log')+observe(code,True))


def adapter(dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    a,b=region(code)
    p.write_text(code[:a]+'\n        lo_select_port(self,changed,prose,all,controls)'+code[b:]+'\n'+helper('data','adapter'))


def generator(tree,dest):
    p=dest/'loop/src/units.rs'
    code=p.read_text()
    p.write_text(code+'\n'+helper('data','sample','adapter','compare')+observe(code,True))


def vectors(paths):
    rows = sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=state=out=1
    calls=[]
    def pack(items):
        return encode(struct.pack('<'+'Q'*len(items),*items))
    for line in rows:
        all_,flags,keys,hits,text,events,gate,hourly,widened=json.loads(line)
        words=keys.copy()
        for op,i,j,answer,closure in events:
            words.extend([op,i,j,answer,len(closure),*closure])
        width=max(width,len(words))
        state=max(state,5+len(flags)+len(keys)//2)
        out=max(out,len((widened or '').encode()),*(len(reason.encode()) for _,reason in hourly))
        args=f'all: {str(all_).lower()}, flags: {encode(bytes(flags))}, hits: {encode(bytes(hits))}, text: {encode(text.encode())}'
        args+=f', raw: {pack(words)}, k: {len(keys)}'
        args+=f', gate: {pack(gate)}, hourly: {pack([r for r,_ in hourly])}'
        args+=f', reasons: {pack([len(v.encode()) for _,v in hourly])}, names: {encode("".join(v for _,v in hourly).encode())}'
        args+=f', widened: {encode((widened or "").encode())}'
        calls.append(f'lo_selection_case({args})')
    header=f"""fn lo_selection_line(kind: u32, name,expected: Slice[u8]) -> bool:
	facets no_gc, fuel
	var dst: FixedArray[u8, {out}]=fixed_new()
	let n=lo_units_select_message(code: kind, name:, edit dst: dst.as_mut_slice().take_mut(expected.len))
	return n==as_u64(expected.len) and dst.as_slice().eq_at(0,expected)

fn lo_selection_case(all: bool, flags,hits,text,raw: Slice[u8], k: u32, gate,hourly,reasons,names,widened: Slice[u8]) -> bool:
	facets no_gc, fuel
	var data: FixedArray[u64, {width}]=fixed_new()
	var cells: FixedArray[u64, {state}]=fixed_new()
	let count=raw.len/8
	for i in 0..<count:
		data[i]=raw.read_u64_le(i*8)
	let keys=data.as_slice().take(k)
	let base=5+k/2
	let n=base+flags.len
	let empty=keys.take(0)
	var op=lo_units_select(reply: 0, answer: 0, all:, rows: flags, paths: keys, hits:, text:, closure: empty, edit s: cells.as_mut_slice().take_mut(n))
	var cursor=k
	while cursor<count:
		if as_u64(op)!=data[cursor]: return false
		if op!=4 and data[cursor+1]!=cells[1]: return false
		if op>2 and data[cursor+2]!=cells[2]: return false
		let answer=data[cursor+3]
		let m=as_u32(data[cursor+4])
		cursor+=5
		let closure=data.as_slice().tail(cursor).take(m)
		op=lo_units_select(reply: op, answer:, all:, rows: flags, paths: keys, hits:, text:, closure:, edit s: cells.as_mut_slice().take_mut(n))
		cursor+=m
	if op!=0 or cells[2]!=as_u64(flags.len): return false
	let why=as_u32(cells[3])
	if why<2:
		if not lo_selection_line(kind: why, name: b"", expected: widened): return false
	else:
		let key=keys[as_u32(cells[4])*2]
		if not lo_selection_line(kind: why, name: text.tail(as_u32(key>>32)).take(as_u32(key)), expected: widened): return false
	var g: u32=0
	var h: u32=0
	var pos: u32=0
	for i in 0..<flags.len:
		let row=cells[base+i]
		if row==1:
			if g==gate.len or gate.read_u64_le(g)!=as_u64(i): return false
			g+=8
		else if row!=0:
			if h==hourly.len or hourly.read_u64_le(h)!=as_u64(i): return false
			let size=as_u32(reasons.read_u64_le(h))
			let reason=names.tail(pos).take(size)
			if row==2:
				if not lo_selection_line(kind: 4, name: b"", expected: reason): return false
			else:
				let owner=cells[as_u32(row)+2]
				if not lo_selection_line(kind: 5, name: text.tail(as_u32(owner>>32)).take(as_u32(owner)), expected: reason): return false
			pos+=size
			h+=8
	return g==gate.len and h==hourly.len and pos==names.len
"""
    tests=[]
    assert rows
    for i in range(0,len(calls),8):
        tests.extend([f'pub fn test_lo_selection_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+8],1):
            tests.append(f'\tif not {call}: return {j}')
        tests.append('\treturn 0')
    return len(rows),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    source=Path('catalog.lsrk').read_text()+Path('budget.lsrk').read_text().split('fn lo_units_command_cmp')[0]
    source+=''.join(Path(n+'.lsrk').read_text() for n in ('resource_lines','timing_paths','select_widen','select','select_reason'))
    changes={
        'all': ('if all:\n\t\ts[3]=1','if not all:\n\t\ts[3]=1'),
        'partial': ('if hits[start+i]==0','if hits[start+i]!=0'),
        'owner': ('if lo_units_timing_bits(value: path, exact: true)==0', 'if lo_units_timing_bits(value: path, exact: true)!=0'),
        'prose': ('if answer!=0:\n\t\t\ts[3]=3', 'if answer==0:\n\t\t\ts[3]=3'),
        'gate': ('and (hit or s[3]!=0)', 'and (hit and s[3]!=0)'),
        'first': ('s[base+row]=3+as_u64(i)','s[base+row]=2'),
        'hit': ('if hits[as_u32(span>>32)+r]!=0','if hits[as_u32(span>>32)+r]==0'),
        'hourly': ('else if hit or all:', 'else if hit and all:'),
        'package': ('if (tag&4)!=0', 'if (tag&4)==0'),
        'reason': ('b"declared gate = false"', 'b"declared gate = true"'),
        'workspace': ('b" is a workspace control file"', 'b" is a control file"'),
        'unknown': ('declare its reader"', 'declare a reader"'),
        'size': ('+as_u64(n)>as_u64(s.len)', '+as_u64(n)>=as_u64(s.len)'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/selection.js',path/'fault.wasm','oracle/selection.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/selection.js fault.wasm oracle/selection.jsonl',
                refused=rejected)
