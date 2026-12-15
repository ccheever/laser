"""Encode inputs and unmodified Rust answers directly into K ROM for Pilot."""
import re
from pathlib import Path


def mutant(source, name):
    _, old, new = next(line.split('|') for line in Path('oracle/mutations.txt').read_text().splitlines()
                       if line.startswith(name+'|'))
    old=old.replace(r'\x7c','|')
    new=new.replace(r'\x7c','|')
    entry=re.search(r'pub fn base_'+name+r'\(.*?\n(?:\t.*\n)+',source)[0]
    assert entry.count(old)==1,(name,old,entry)
    # Give each test an isolated copy of the altered entry. Shared callees
    # and dependencies (notably cbrt -> fma) keep their original bodies.
    body=entry.replace(old,new).replace('pub fn base_','fn mutant_',1)
    return body,old+' -> '+new


def vectors(i, signature, name, data, distinct=True):
    f,labels,w=signature(i)
    width=w//8
    stride=width*(len(labels)+1)
    encoded={}
    samples=[]
    for line in data.splitlines():
        values=list(map(int,line.split()))
        args=values[:len(labels)]
        if f=='sincos':args[1]&=1
        if f=='powi':args[1]&=0xffffffff
        key=b''.join((a%(1<<w)).to_bytes(width,'little') for a in args)
        word=values[-1].to_bytes(width,'little')
        previous=encoded.setdefault(key,word)
        if previous != word:
            inf = 0x7f800000 if w==32 else 0x7ff0000000000000
            mask = (1<<(w-1))-1
            assert all(int.from_bytes(v,'little') & mask > inf for v in (word,previous))
        samples.append(key+word)
    def field(j):
        pos=f'off+%{width*j}'
        if w==32:return f's.read_u32_le({pos})'
        return f'base_replay_word(s:,pos: {pos})'
    args=[]
    for j,label in enumerate(labels):
        val=field(j)
        if label=='cosine':val+='!=0'
        if label=='n':val='as_i32('+val+')'
        args.append(label+': '+val)
    code=[f"""fn replay_{name}(s: Slice[u8]) -> bool:
	facets fuel
	let count=s.len/{stride}
	for j in 0..<count:
		let off=j*%{stride}
		if not replay_equal_{w}(actual: base_{name}({', '.join(args)}),expected: {field(len(args))}): return false
	return true
"""]
    data=b''.join(k+v for k,v in encoded.items())
    count=len(encoded)
    if not distinct:
        data=b''.join(samples)
        count=len(samples)
    for j in range(0,count,128):
        text=''.join(f'\\x{c:02x}' for c in data[j*stride:(j+128)*stride])
        code.append(f'pub fn test_base_{name}_{j}() -> bool:\n\treturn replay_{name}(b"{text}")\n')
    return ''.join(code),count


WORD = '''fn replay_equal_32(actual,expected: u32) -> bool:
	if actual==expected: return true
	return (actual&0x7fffffff)>0x7f800000 and (expected&0x7fffffff)>0x7f800000

fn replay_equal_64(actual,expected: u64) -> bool:
	if actual==expected: return true
	return (actual&0x7fffffffffffffff)>0x7ff0000000000000 and (expected&0x7fffffffffffffff)>0x7ff0000000000000

fn base_replay_word(s: Slice[u8],pos: u32) -> u64:
	let lo=as_u64(s.read_u32_le(pos))
	let hi=as_u64(s.read_u32_le(pos+%4))
	return (hi<<32)|lo
'''

def replay(ids, names, signature, source, run, work, binary, laser, info):
    tests=[WORD]
    mutations=[]
    changed=[]
    for i in ids:
        name=names[i]
        data=run(binary,'vectors',name)
        (work/(name+'.txt')).write_text(data)
        code,count=vectors(i,signature,name,data)
        tests.append(code)
        body,edit=mutant(source,name)
        mutations.append(body)
        changed.append(code.replace('actual: base_'+name+'(','actual: mutant_'+name+'('))
        info[name]=dict(vectors=count,tests=code.count('pub fn'),mutation=edit)
    src=work/f'cases_{ids[0]}.lsrk'
    src.write_text(source+'\n'+'\n'.join(tests))
    output=run(laser,'test',src)
    run(laser,'build',src,'--target=wasm32','--release','--lean','-o',work/'cases.wasm')
    expected=sum(info[names[i]]['tests'] for i in ids)
    assert f'{expected}/{expected} passed' in output,output[-300:]
    run('node','oracle/wasm.js',work/'cases.wasm',str(expected))
    badsrc=work/f'mutants_{ids[0]}.lsrk'
    badsrc.write_text('\n'.join([source,tests[0]]+mutations+changed))
    bad=run(laser,'test',badsrc,fail=True)
    (work/f'refused_{ids[0]}.txt').write_text(bad)
    for i in ids:
        name=names[i]
        assert re.search('FAIL test_base_'+name+r'_\d+: pilot=Ok\(0\)',bad),(name,bad[:500])
        info[name].update(refused=True,wasm=True)
    print(names[ids[0]],names[ids[-1]],output.strip()[-100:],flush=True)


def pilot(ids, names, signature, source, run, work, binary, laser, count, start):
    """Restartable ranges from the same generator as the native/wasm stream."""
    import time
    src=work/'pilot.lsrk'
    for off in range(start,start+count,8192):
        n=min(start+count-off,8192)
        for j in range(0,len(ids),8):
            group=ids[j:j+8]
            code=[source,WORD]
            for i in group:
                data=run(binary,'shard',names[i],str(n),str(off))
                tests,total=vectors(i,signature,names[i],data,distinct=False)
                assert total==n
                code.append(tests)
            src.write_text('\n'.join(code))
            before=time.monotonic()
            output=run(laser,'test',src)
            expected=len(group)*((n+127)//128)
            assert f'{expected}/{expected} passed' in output,output[-300:]
            print('pilot',off,n,','.join(names[i] for i in group),
                  round(time.monotonic()-before,3),flush=True)


def audit_mutations(names, signature, source, run, work, laser):
    """Exercise the missed helper edits from both audits on the Rust replay."""
    import csv
    refused = []
    with open('oracle/audit.tsv') as f:
        for case in csv.DictReader(f,delimiter='\t'):
            targets = case['entry'].split(',')
            old, new = case['original'], case['mutant']
            assert source.count(old) == 1, case
            code = [source.replace(old,new),WORD]
            for name in targets:
                inputs = (work/(name+'.txt')).read_text()
                tests, _ = vectors(names.index(name),signature,name,inputs)
                code.append(tests)
            mutant = work/(case['id']+'.lsrk')
            mutant.write_text('\n'.join(code))
            bad = run(laser,'test',mutant,fail=True)
            for name in targets:
                hit = re.search('FAIL (test_base_'+name+r'_\d+): pilot=Ok\(0\)',bad)
                assert hit, (case, name, bad[-500:])
                refused.append(dict(id=case['id'],test=hit[1]))
    return refused
