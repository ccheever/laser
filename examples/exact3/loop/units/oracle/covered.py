from pathlib import Path
import json
import struct
from budget import encode
from command import item
import fixture


def reference(tree):
    text=(tree/'loop/src/units/table_checks.rs').read_text()
    fn=item(text,'covered_path')
    fn=fn.replace('fn covered_path(root: &Path, units: &Units, unit: &Unit, word: &str)',
       'fn lo_stock_path(word: &str, mut resolve: impl FnMut(Option<&Path>)->Option<PathBuf>, mut read:impl FnMut(&str)->bool)')
    fn=fn.replace('let covered =','let mut covered =')
    fn=fn.replace('units.reads(unit, path, None).is_some()', 'read(path)')
    fn=fn.replace('let root = root.canonicalize().ok()?;', 'let root = resolve(None)?;')
    fn=fn.replace('root.join(word).canonicalize().ok()?', 'resolve(Some(&root.join(word)))?')
    assert all(v in fn for v in ['read(path)','resolve(None)','resolve(Some','lo_stock_path'])
    return fn


def helper(name):
    return Path('oracle','covered_'+name+'.rs').read_text()+'\n'


def instrument(tree,dest):
    p=dest/'loop/src/units/table_checks.rs'
    fixture.intercept(p,'covered_path','''
        lo_path_record(word,|path|path.unwrap_or(root).canonicalize().ok(),
                       |name|units.reads(unit,name,None).is_some())''')
    p.write_text(p.read_text()+'\n'+reference(tree)+helper('sample')+helper('log'))


def adapter(dest):
    p=dest/'loop/src/units/table_checks.rs'
    fixture.intercept(p,'covered_path','''
        lo_covered(word,|path|path.unwrap_or(root).canonicalize().ok(),
                   |name|units.reads(unit,name,None).is_some())''')
    p.write_text(p.read_text()+'\n'+helper('adapter'))


def generator(tree,dest):
    p=dest/'loop/src/units/table_checks.rs'
    p.write_text(p.read_text()+'\n'+reference(tree)+helper('sample')+helper('adapter')+helper('compare'))


def vectors(paths):
    rows=sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=1
    calls=[]
    for row in rows:
        word,queries,reads,result=json.loads(row)
        root=bytes(queries[0][1] or [])
        assert queries[0][0] is None
        name=word.encode()
        joined=target=b''
        if root:
            a,b=queries[1]
            joined=bytes(a)
            target=bytes(b or [])
        width=max(width,len(root)+len(target)+len(name)+1)
        passed=sum(int(v)<<i for i,(_,v) in enumerate(reads))
        values=[x.encode() for x,_ in reads]+[b'',b'']
        assert result is None or bytes(result)==target
        loans=dict(word=name,root=root,joined=joined,target=target,first=values[0],second=values[1])
        args=', '.join(f'{k}: {encode(v)}' for k,v in loans.items())
        calls.append(f'lo_covered_case({args}, count: {len(reads)}, accepted: {passed}, ok: {str(result is not None).lower()})')
    header=f"""fn lo_covered_case(word, root, joined, target, first, second: Slice[u8], count, accepted: u32, ok: bool) -> u32:
	facets no_gc, fuel
	var state: FixedArray[u64,18]=fixed_new()
	var reply: FixedArray[u64,6]=fixed_new()
	var bytes: FixedArray[u8,{width}]=fixed_new()
	var seen: u32=0
	var capacity: u32=0
	var action: u32=0
	for i in 0..<7:
		let op=lo_units_covered_step(action:, operation: 2, input: word, edit state: state.as_mut_slice(), edit bytes: bytes.as_mut_slice().take_mut(capacity), reply: reply.as_slice())
		action=1
		if op==0:
			if seen!=count or (state[11]==0)!=ok: return 1
			if ok:
				if state[12]!=as_u64(target.len): return 2
				if not bytes.as_slice().eq_at(as_u32(state[9]),target): return 3
			return 0
		if state[1]!=as_u64(i+1): return 4
		reply[0]=state[1]
		reply[1]=0
		reply[2]=0
		reply[3]=state[2]
		reply[4]=state[3]
		reply[5]=0
		let at=as_u32(state[7])
		if op==37:
			if i==0:
				if root.len==0: reply[2]=1
				reply[5]=as_u64(root.len)
			else:
				if i!=2 or state[8]!=as_u64(joined.len) or not bytes.as_slice().eq_at(at,joined): return 5
				if target.len==0: reply[2]=1
				reply[5]=as_u64(target.len)
		else if op==1:
			capacity=as_u32(state[6])
			let offset=as_u32(state[9])
			if i==1:
				for j in 0..<root.len:
					bytes[offset+j]=root[j]
				reply[5]=as_u64(root.len)
			else:
				if i!=3: return 6
				for j in 0..<target.len:
					bytes[offset+j]=target[j]
				reply[5]=as_u64(target.len)
		else if op==20:
			if seen>=count: return 7
			if seen==0:
				if state[8]!=as_u64(first.len) or not bytes.as_slice().eq_at(at,first): return 8
			else:
				if state[8]!=as_u64(second.len) or not bytes.as_slice().eq_at(at,second): return 9
			reply[1]=as_u64((accepted>>seen)&1)
			seen+=1
		else: return 10
	return 11
"""
    tests=[]
    assert rows
    for i in range(0,len(calls),16):
        tests.extend([f'pub fn test_lo_covered_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+16],1):
            tests.append(f'\tif {call}!=0: return {j}')
        tests.append('\treturn 0')
    return len(rows),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    source=Path('covered.lsrk').read_text()
    changes={
        'absolute': ('word[0]==47','word[0]==46'),
        'parent': ('start,b".."','start,b".x"'),
        'separator': ('dst[used]=47','dst[used]=46'),
        'prefix': ('path[start]!=47','path[start]==47'),
        'unicode': ('base_validate(s: path.tail(start))!=','base_validate(s: path.tail(start))=='),
        'stale': ('reply[4]!=state[3]','reply[4]!=state[3]+1'),
        'cancel': ('if action==2:', 'if action==4:'),
        'relative': ('if bytes[0]!=47:', 'if bytes[0]==47:'),
        'checked': ('if reply[1]==0:', 'if reply[1]!=0:'),
        'published': ('s[12]=s[17]', 's[12]=s[16]'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/covered.js',path/'fault.wasm','oracle/covered.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/covered.js fault.wasm oracle/covered.jsonl',
                refused=rejected)
