from pathlib import Path
import fixture
import json
import struct
from budget import encode


def add(dest,*kinds):
    p=dest/'loop/src/units.rs'
    with p.open('a') as f:
        for kind in ['data',*kinds]:
            f.write('\n'+Path('oracle','lookup_'+kind+'.rs').read_text())
        # The adapter and the comparison ask the published owner map.
        if 'adapter' in kinds:
            f.write('\n'+Path('oracle','owner_adapter.rs').read_text())
    return p


def instrument(dest):
    p=add(dest,'sample','log')
    fixture.intercept(p,'owner','''
        let before=self.work.counts().path_checks;
        let result=self.stock_owner(path);
        lo_owner_log(self,path,result,self.work.counts().path_checks-before);
        result''')
    fixture.intercept(p,'reads_unit_file','''
        let result=self.stock_reads_unit_file(path);
        lo_read_log(self,path,result);
        result''')


def adapter(dest):
    p=add(dest,'adapter')
    fixture.intercept(p,'owner','''
        let (owner,_calls)=lo_owner(self,path);
        count_selection!(self.work.path_checks(_calls));
        owner''')
    fixture.intercept(p,'reads_unit_file','lo_reads_file(self,path)')


def records(paths):
    # Tag 2 repeats the preceding directory table within this file.
    # A tag 1 read is independent and never changes the table.
    owners, reads = {}, set()
    for p in paths:
        group = None
        with p.open() as stream:
            for line in stream:
                mode,path,*rest=json.loads(line)
                if mode==1:
                    keys,text,whole,source,answer=rest
                    reads.add((path,tuple(keys),bytes(text),whole,source,answer))
                    continue
                if mode==0:
                    keys,text,*rest=rest
                    group=owners.setdefault((tuple(keys),bytes(text)),set())
                assert mode in (0,2) and group is not None
                visits,entry=rest
                group.add((path,visits,entry))
    return owners,reads


def vectors(paths):
    owners,reads=records(paths)
    calls=[]
    width=1
    for path,keys,text,whole,source,answer in sorted(reads,key=repr):
        width=max(width,len(keys))
        packed=struct.pack('<'+'Q'*len(keys),*keys)
        prefix=f'path: {encode(path.encode())}, slots: {encode(packed)}, text: {encode(text)}'
        args=f'whole: {str(whole).lower()}, sourced: {str(source is not None).lower()}, source: {encode((source or "").encode())}'
        calls.append(f'lo_lookup_read({prefix}, {args})!={str(answer).lower()}')
    # A wrapper holds the table once, even for thousands of queries.
    # Limit each test to 16 paths so Pilot keeps the same fuel budget.
    batches=[]
    for number,((keys,text),group) in enumerate(sorted(owners.items())):
        width=max(width,len(keys))
        packed=struct.pack('<'+'Q'*len(keys),*keys)
        table=f'slots: {encode(packed)}, text: {encode(text)}'
        rows=sorted(group)
        if len(rows)<=16:
            for path,visits,entry in rows:
                calls.append(f'not lo_lookup_owner(path: {encode(path.encode())}, {table}, expected: {(visits<<32)|entry})')
            continue
        batches.extend([f'fn lo_lookup_table_{number}(names, expected: Slice[u8]) -> bool:',
                        '\tfacets no_gc, fuel',
                        f'\treturn lo_lookup_many({table}, names:, expected:)'])
        for start in range(0,len(rows),16):
            payload=bytearray()
            expected=bytearray()
            for path,visits,entry in rows[start:start+16]:
                payload.extend(path.encode())
                expected.extend(struct.pack('<III',len(payload),entry,visits))
            batches.extend([f'pub fn test_lo_lookup_table_{number}_{start}() -> u32:',
                            '\tfacets no_gc, fuel',
                            f'\tif not lo_lookup_table_{number}(names: {encode(payload)}, expected: {encode(expected)}): return 1',
                            '\treturn 0'])
    header=f"""fn lo_lookup_owner(path, slots, text: Slice[u8], expected: u64) -> bool:
	facets no_gc, fuel
	var dirs: FixedArray[u64, {width}]=fixed_new()
	var cells: FixedArray[u32, {2*width+1}]=fixed_new()
	let n=slots.len/8
	for i in 0..<n:
		dirs[i]=slots.read_u64_le(8*i)
	let size=2*n+1
	let short=lo_units_dirs(dirs: dirs.as_slice().take(n), text:, edit slots: cells.as_mut_slice().take_mut(size-1))
	if short!=as_u64(size): return false
	let need=lo_units_dirs(dirs: dirs.as_slice().take(n), text:, edit slots: cells.as_mut_slice().take_mut(size))
	if need!=as_u64(size): return false
	return lo_units_owner(path:, text:, dirs: dirs.as_slice().take(n), slots: cells.as_slice().take(size))==expected

fn lo_lookup_many(slots, text, names, expected: Slice[u8]) -> bool:
	facets no_gc, fuel
	var start: u32=0
	for i in 0..<expected.len/12:
		let end=expected.read_u32_le(i*12)
		let answer=expected.read_u64_le(i*12+4)
		if not lo_lookup_owner(path: names.take(end).tail(start), slots:, text:, expected: answer): return false
		start=end
	return start==names.len

fn lo_lookup_read(path, slots, text: Slice[u8], whole, sourced: bool, source: Slice[u8]) -> bool:
	facets no_gc, fuel
	var keys: FixedArray[u64, {width}]=fixed_new()
	let n=slots.len/8
	for i in 0..<n:
		keys[i]=slots.read_u64_le(8*i)
	return lo_units_reads_file(path:, whole:, sourced:, source:, keys: keys.as_slice().take(n), text:)
"""
    tests=[]
    count=len(reads)+sum(map(len,owners.values()))
    assert count
    for i in range(0,len(calls),16):
        tests.extend([f'pub fn test_lo_lookup_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+16],1):
            tests.append(f'\tif {call}: return {j}')
        tests.append('\treturn 0')
    return count,header+'\n'.join(tests+batches)+'\n'


def faults(run,laser,path):
    source=Path('catalog.lsrk').read_text()+Path('lookup.lsrk').read_text()
    changes={
        'exact': ('if entry!=0: return (checks', 'if entry==0: return (checks'),
        'probe': ('checks+=1', 'checks+=2'),
        'root': ('((checks+1)<<32)', '(checks<<32)'),
        'prefix': ('if path[end]==47:', 'if path[end]==48:'),
        'write': ('slots[slot]=i+1','slots[slot]=i'),
        'short': ('if need>as_u64(slots.len)', 'if need>=as_u64(slots.len)'),
        'whole': ('if whole: return true','if whole: return false'),
        'source': ('if sourced and lo_units_equal', 'if not sourced and lo_units_equal'),
        'directory': ('b"loop/tables/units"', 'b"loop/tables/unit"'),
        'declared': ('if lo_units_equal(text: name, word: path): return true','if lo_units_equal(text: name, word: path): return false'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/lookup.js',path/'fault.wasm','oracle/lookup.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/lookup.js fault.wasm oracle/lookup.jsonl',
                refused=rejected)
