from pathlib import Path
import json
import struct
from budget import encode


def reference(src):
    start=src.index('        let mut commands = HashMap::new();')
    end=src.index('        let paths = self.path_cases();',start)
    total=src.index('        let wide_ms =',end)
    return ('impl Units {\n    fn lo_wide_reference(&self) -> (u64,Vec<String>) {\n'+
            src[start:end]+src[total:src.index('\n',total)]+'\n        (wide_ms,errors)\n    }\n}\n')


def helper(name):
    return Path('oracle','wide_'+name+'.rs').read_text()+'\n'


def instrument(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    start=code.index('        let mut commands = HashMap::new();')
    end=code.index('        let paths = self.path_cases();',start)
    total=code.index('\n', code.index('        let wide_ms =',end))
    p.write_text(code[:start]+'        let lo_before=self.work.counts().steps;\n'+code[start:end]+
                 '        let lo_steps=self.work.counts().steps-lo_before;\n'+
                 '        let lo_command_errors=errors.clone();\n'+code[end:total]+
                 '\n        lo_wide_log(self,&lo_command_errors,wide_ms,lo_steps);'+code[total:]+
                 '\n'+helper('data')+reference(code)+helper('log'))


def adapter(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    start=code.index('        let mut commands = HashMap::new();')
    end=code.index('        let paths = self.path_cases();',start)
    total=code.index('        let wide_ms =',end)
    p.write_text(code[:start]+'        let (wide_ms,mut errors)=lo_wide(self);\n'+
                 code[end:total]+code[code.index('\n',total):]+'\n'+helper('data')+helper('adapter'))


def generator(dest):
    p=dest/'loop/src/units/budget.rs'
    code=p.read_text()
    p.write_text(code+'\n'+helper('data')+reference(code)+helper('adapter')+helper('compare'))


def vectors(paths):
    rows=sorted({line for p in paths for line in p.read_text().splitlines()})
    calls=[]
    size=limit=1
    for line in rows:
        words,text,flags,ids,errors,total,steps=json.loads(line)
        size=max(size,len(words))
        limit=max(limit,*(len(error.encode()) for error in errors),1)
        packed=struct.pack('<'+'Q'*len(words),*words)
        def pack(strings):
            return encode(b''.join(struct.pack('<I',len(s.encode()))+s.encode() for s in strings))
        calls.append(f'''pub fn test_lo_wide_{len(calls)}() -> u32:
	facets no_gc, fuel
	return lo_wide_case(packed: {encode(packed)}, text: {encode(text.encode())}, flags: {encode(bytes(flags))}, names: {pack(ids)}, messages: {pack(errors)}, total: {total}, steps: {steps})
''')
    assert rows
    header=f"""fn lo_wide_case(packed, text, flags, names, messages: Slice[u8], total, steps: u64) -> u32:
	facets no_gc, fuel
	var words: FixedArray[u64, {size}]=fixed_new()
	var result: FixedArray[u64, {3+8*(size//5)}]=fixed_new()
	var bytes: FixedArray[u8, {limit}]=fixed_new()
	let n=packed.len/8
	for i in 0..<n:
		words[i]=packed.read_u64_le(i*8)
	let rows=words.as_slice().take(n)
	let size=3+8*flags.len
	let short=lo_units_wide(rows:, text:, flags:, checked: true, edit cells: result.as_mut_slice().take_mut(size-1))
	if short!=1: return 1
	let status=lo_units_wide(rows:, text:, flags:, checked: true, edit cells: result.as_mut_slice().take_mut(size))
	if status!=0: return 2
	if result[0]!=total or result[1]!=steps: return 3
	var cursor: u32=0
	var read: u32=0
	var seen: u32=0
	let errors=as_u32(result[2])
	for i in 0..<flags.len:
		let length=names.read_u32_le(cursor)
		cursor+=4
		if seen<errors and result[3+seen]==as_u64(i):
			if read>messages.len or messages.len-read<4: return 4
			let count=messages.read_u32_le(read)
			read+=4
			let need=lo_units_wide_message(id: names.tail(cursor).take(length), edit dst: bytes.as_mut_slice().take_mut(count))
			if need!=as_u64(count): return 5
			if not messages.eq_at(read,bytes.as_slice().take(count)): return 6
			read+=count
			seen+=1
		cursor+=length
	if read!=messages.len or seen!=errors: return 7
	return 0
"""
    return len(rows),header+'\n'.join(calls)


def faults(run,laser,path):
    source=''.join(Path(n+'.lsrk').read_text() for n in ('catalog','budget','resource_lines','wide'))
    changes={
        'absent_budget': ('if (flags[i]&4)!=(flags[prev]&4): return true','if (flags[i]&4)!=(flags[prev]&4): return false'),
        'measured': ('if rows[a+3]!=rows[b+3]: return true','if rows[a+3]!=rows[b+3]: return false'),
        'budget': ('return rows[a+4]!=rows[b+4]','return rows[a+4]==rows[b+4]'),
        'ignored': ('if lo_units_gate(setting:', 'if not lo_units_gate(setting:'),
        'last': ('cells[at]=as_u64(i)+1','cells[at]=as_u64(i)'),
        'steps': ('steps+=1','steps+=2'),
        'wide_sum': ('cells[0]=sum','cells[0]=sum+%1'),
        'overflow': ('if checked and next<sum', 'if checked and next>sum'),
        'failure': ('identical commands need','matching commands need'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/wide.js',path/'fault.wasm','oracle/wide.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/wide.js fault.wasm oracle/wide.jsonl',
                refused=rejected)
