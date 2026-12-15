from pathlib import Path
import json
import struct
import fixture
from command import item
from budget import encode


def reference(tree):
    root=tree/'loop/src/units'
    game=(root/'game_scope.rs').read_text()
    i=game.index('        !command.contains(')
    game=game[i:game.index('\n    }',i)].replace('self.step(step)','check(step,None)')
    bun=item((root/'table_checks.rs').read_text(),'bun_files')
    bun=bun[bun.index('    let steps'):bun.rindex('\n}')]
    bun=bun.replace('covered_path(root, units, unit, file).is_some()','check(step,Some(file))')
    src="""fn lo_stock_chain<'a>(command:&str,bun:bool,parse:impl FnOnce()->Option<&'a [LoStep]>,
        mut check:impl FnMut(&LoStep,Option<&String>)->bool) -> bool {
    if bun {
"""+bun+"""
    } else {
"""+game+"""
    }
}
"""
    assert src.count('crate::hourly::artifacts::steps(command)')==2
    return src.replace('crate::hourly::artifacts::steps(command)','parse()')


def helper(name):
    return Path('oracle','chain_'+name+'.rs').read_text()+'\n'


def shared():
    return 'use crate::hourly::artifacts::{Step as LoStep, steps as lo_parse};\n'


def patch(dest,name):
    root=dest/'loop/src/units'
    path=root/'table_checks.rs'
    fixture.intercept(path,'bun_files',f'''
    {name}(command,true,|_,file|covered_path(root,units,unit,file.unwrap()).is_some())''')
    game=root/'game_scope.rs'
    fixture.intercept(game,'command',f'''
        super::blocking_policy::{name}(command,false,|step,_|self.step(step))''')
    return path


def instrument(tree,dest):
    p=patch(dest,'lo_chain_record')
    p.write_text(p.read_text()+'\n'+shared()+reference(tree)+helper('sample')+helper('log'))


def adapter(dest):
    p=patch(dest,'lo_chain')
    p.write_text(p.read_text()+'\n'+shared()+helper('adapter'))


def generator(tree,dest):
    p=dest/'loop/src/units/table_checks.rs'
    p.write_text(p.read_text()+'\n'+shared()+reference(tree)+helper('sample')+helper('adapter')+helper('compare'))


def vectors(paths):
    rows=sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=1
    calls=[]
    for row in rows:
        command,bun,parsed,steps,visits,answer=json.loads(row)
        keys=[]
        words=[]
        data=bytearray()
        def add(word):
            value=word.encode()
            n=(len(data)<<32)|len(value)
            data.extend(value)
            return n
        for join,args in steps or []:
            keys.extend([2**64-1 if join is None else add(join),(len(words)<<32)|len(args)])
            words.extend(add(s) for s in args)
        width=max(width,len(keys)+len(words))
        packed=struct.pack('<'+'Q'*(len(keys)+len(words)),*keys,*words)
        tape=b''.join(struct.pack('<QB',token,int(ok)) for token,ok in visits)
        flag=0 if not parsed else 3 if steps is None else 2
        fields=dict(command=command.encode(),data=packed,text=data,tape=tape)
        params=', '.join(f'{k}: {encode(v)}' for k,v in fields.items())
        calls.append(f'lo_chain_case({params}, split: {len(keys)}, flag: {flag}, bun: {str(bun).lower()}, answer: {int(answer)})')
    header=f"""fn lo_chain_case(command, data, text, tape: Slice[u8], split: u32, flag: u64, bun: bool, answer: u64) -> u32:
	facets no_gc, fuel
	var keys: FixedArray[u64, {width}]=fixed_new()
	let n=data.len/8
	for i in 0..<n:
		keys[i]=data.read_u64_le(i*8)
	let spans=keys.as_slice().take(n)
	let rows=spans.take(split)
	let words=spans.tail(split)
	var reply=lo_units_chain(bun:, action: 0, command:, rows:, words:, text:)
	if flag!=0:
		if reply!=2: return 1
		reply=lo_units_chain(bun:, action: flag, command:, rows:, words:, text:)
	for i in 0..<tape.len/9:
		if reply!=tape.read_u64_le(9*i): return 2
		if tape[9*i+8]==0: reply=1
		reply=lo_units_chain(bun:, action: reply, command:, rows:, words:, text:)
	if reply!=answer: return 3
	return 0
"""
    tests=[]
    assert rows
    for i in range(0,len(calls),16):
        tests.extend([f'pub fn test_lo_chain_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+16],1):
            tests.append(f'\tif {call}!=0: return {j}')
        tests.append('\treturn 0')
    return len(rows),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    scope=Path('scope.lsrk').read_text()
    prefix=scope[scope.index('fn lo_units_arg_is'):scope.index('@export_abi')]
    source=Path('chain.lsrk').read_text()
    changes={
        'cr': ('command[i]==13','command[i]==14'),
        'lf': ('command[i]==10','command[i]==11'),
        'failed': ('if action==1: return 0','if action==1: return 1'),
        'parse': ('if bun: return 1','if bun: return 0'),
        'join': ('b"&&"', 'b"||"'),
        'next': ('next<args.len','next<=args.len'),
        'bun': ('name: b"bun"', 'name: b"bin"'),
        'test': ('name: b"test"', 'name: b"best"'),
        'file': ('return token|2','return token|3'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(prefix+source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/chain.js',path/'fault.wasm','oracle/chain.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/chain.js fault.wasm oracle/chain.jsonl',
                refused=rejected)
