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


def vectors(i, signature, name, data):
    f,labels,w=signature(i)
    width=w//8
    stride=width*(len(labels)+1)
    encoded={}
    for line in data.splitlines():
        values=list(map(int,line.split()))
        args=values[:len(labels)]
        if f=='sincos':args[1]&=1
        if f=='powi':args[1]&=0xffffffff
        key=b''.join((a%(1<<w)).to_bytes(width,'little') for a in args)
        word=values[-1].to_bytes(width,'little')
        assert encoded.setdefault(key,word)==word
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
		if base_{name}({', '.join(args)})!={field(len(args))}: return false
	return true
"""]
    data=b''.join(k+v for k,v in encoded.items())
    for j in range(0,len(encoded),128):
        text=''.join(f'\\x{c:02x}' for c in data[j*stride:(j+128)*stride])
        code.append(f'pub fn test_base_{name}_{j}() -> bool:\n\treturn replay_{name}(b"{text}")\n')
    return ''.join(code),len(encoded)


def replay(ids, names, signature, source, run, work, binary, laser, info):
    tests=['''fn base_replay_word(s: Slice[u8],pos: u32) -> u64:
	let lo=as_u64(s.read_u32_le(pos))
	let hi=as_u64(s.read_u32_le(pos+%4))
	return (hi<<32)|lo
''']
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
        changed.append(code.replace('if base_'+name+'(','if mutant_'+name+'('))
        info[name]=dict(vectors=count,tests=code.count('pub fn'),mutation=edit)
    src=work/f'cases_{ids[0]}.lsrk'
    src.write_text(source+'\n'+'\n'.join(tests))
    output=run(laser,'test',src)
    run(laser,'build',src,'--target=wasm32','--release','--lean','-o',work/'cases.wasm')
    run('node','oracle/wasm.js',work/'cases.wasm')
    badsrc=work/f'mutants_{ids[0]}.lsrk'
    badsrc.write_text('\n'.join([source,tests[0]]+mutations+changed))
    bad=run(laser,'test',badsrc,fail=True)
    (work/f'refused_{ids[0]}.txt').write_text(bad)
    for i in ids:
        name=names[i]
        assert re.search('test_base_'+name+r'_\d+',bad),(name,bad[:500])
        info[name].update(refused=True,wasm=True)
    print(names[ids[0]],names[ids[-1]],output.strip()[-100:],flush=True)
