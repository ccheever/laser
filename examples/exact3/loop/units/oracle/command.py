from pathlib import Path
import json
import struct
from budget import encode
import fixture


def item(code,name):
    start=code.index('fn '+name+'(')
    return code[start:code.index('\n}',start)+2]+'\n'


def stock(tree):
    text=(tree/'loop/src/units/table_checks.rs').read_text()
    constants=text[text.index('const BLOCKING_SCRIPTS'):text.index('/// Each blocking')]
    file=item(text,'test_file').replace('root: &Path, units: &Units, unit: &Unit, ','covered: &mut dyn FnMut(&str) -> bool, ')
    file=file.replace('covered_path(root, units, unit, word).is_some_and(|path| path.is_file())','covered(word)')
    check=item(text,'check_command').replace('fn check_command(root: &Path, units: &Units, unit: &Unit)', 'pub(super) fn run(command: &str, covered: &mut dyn FnMut(&str) -> bool)')
    check=check.replace('    let command = unit.check.as_str();','').replace('test_file(root, units, unit, file)', 'test_file(covered, file)')
    return ('mod lo_command_stock {\n'+constants+item(text,'literal')+item(text,'words')+
            item(text,'flags')+file+check+'}\n')


def helper(name):
    return Path('oracle','command_'+name+'.rs').read_text()+'\n'


def instrument(tree,dest):
    p=dest/'loop/src/units/table_checks.rs'
    fixture.intercept(p,'check_command','''
        LO_VISITS.with(|v|v.borrow_mut().clear());
        let reply=stock_check_command(root,units,unit);
        LO_VISITS.with(|v|lo_command_log(&unit.check,&v.borrow(),&reply));
        reply''')
    s=p.read_text()
    check='covered_path(root, units, unit, word).is_some_and(|path| path.is_file())'
    assert s.count(check)==1
    s=s.replace(check,'lo_visit(word,'+check+')')
    p.write_text(s+'\n'+stock(tree)+helper('sample')+helper('log'))


def adapter(dest):
    p=dest/'loop/src/units/table_checks.rs'
    fixture.intercept(p,'check_command','''
        lo_command(&unit.check,|word|covered_path(root,units,unit,word).is_some_and(|path|path.is_file()))''')
    p.write_text(p.read_text()+'\n'+helper('adapter'))


def generator(tree,dest):
    p=dest/'loop/src/units/table_checks.rs'
    p.write_text(p.read_text()+'\n'+stock(tree)+helper('sample')+helper('adapter')+helper('compare'))


def vectors(paths):
    rows=sorted({line for p in paths for line in p.read_text().splitlines()})
    calls=[]
    width=limit=1
    queries=0
    for line in rows:
        command,visits,message=json.loads(line)
        tape=b''.join(struct.pack('<IB',len(w.encode()),int(ok))+w.encode() for w,ok in visits)
        width=max(width,len(command)//2+1)
        limit=max(limit,len(message))
        queries+=len(visits)
        calls.append(f'lo_command_case(command: {encode(bytes(command))}, visits: {encode(tape)}, message: {encode(bytes(message))})')
    header=f"""fn lo_command_case(command, visits, message: Slice[u8]) -> u32:
	facets no_gc, fuel
	var words: FixedArray[u64, {width}]=fixed_new()
	var state: FixedArray[u32, {width+7}]=fixed_new()
	var bytes: FixedArray[u8, {limit}]=fixed_new()
	let n=command.len/2+1
	let short=lo_units_command_step(action: 0, command:, edit words: words.as_mut_slice().take_mut(n-1), edit state: state.as_mut_slice().take_mut(n+7))
	if short!=12: return 1
	var cursor: u32=0
	var action: u32=0
	for i in 0..<visits.len+1:
		let code=lo_units_command_step(action:, command:, edit words: words.as_mut_slice().take_mut(n), edit state: state.as_mut_slice().take_mut(n+7))
		if state[0]>command.len or state[1]>command.len-state[0]: return 2
		let word=command.tail(state[0]).take(state[1])
		if code==11:
			if visits.len-cursor<5: return 3
			let count=visits.read_u32_le(cursor)
			action=2
			if visits[cursor+4]!=0: action=1
			cursor+=5
			if count!=word.len or count>visits.len-cursor: return 4
			if not visits.eq_at(cursor,word): return 5
			cursor+=count
		else:
			if cursor!=visits.len: return 6
			if code==0:
				if message.len!=0: return 7
				return 0
			if code>10 or message.len==0: return 8
			let need=lo_units_command_message(reason: code, word:, edit dst: bytes.as_mut_slice().take_mut(message.len))
			if need!=as_u64(message.len): return 9
			if not bytes.as_slice().eq_at(0,message): return 10
			return 0
	return 11
"""
    tests=[]
    assert rows
    for i in range(0,len(calls),16):
        tests.extend([f'pub fn test_lo_command_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+16],1):
            tests.append(f'\tif {call}!=0: return {j}')
        tests.append('\treturn 0')
    return dict(distinct=len(rows),requests=queries),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    source=''.join(Path(n+'.lsrk').read_text() for n in ('command','files','command_lines','catalog','table_checks','resource_lines','flags'))
    changes={
        'assignment': ('b"CARGO_INCREMENTAL"','b"CARGO_INCREMENTAX"'),
        'ceiling': ('if sum>0xffffffff:', 'if sum>=0xffffffff:'),
        'named': ('bun install --frozen-lockfile','bun install --lockfile'),
        'trim': ('if not base_whitespace(x:', 'if base_whitespace(x:'),
        'join': ('command[i]==38 and', 'command[i]==39 and'),
        'separator': ('text: b"--"):', 'text: b"---"):'),
        'cargo': ('text: b"cargo"):', 'text: b"cargox"):'),
        'bun': ('text: b"bun"):', 'text: b"bunx"):'),
        'filename': ('suffix: b"_spec"', 'suffix: b"_speC"'),
        'extension': ('text: ext, word: b"tsx"', 'text: ext, word: b"svg"'),
        'stop': ('if action==2: return 6', 'if action==2: return 0'),
        'message': ('blocking checks cannot use ', 'blocking checks may use '),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/command.js',path/'fault.wasm','oracle/command.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/command.js fault.wasm oracle/command.jsonl',
                refused=rejected)
