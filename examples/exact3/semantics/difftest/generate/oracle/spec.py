"""Insert probes at decisions in a scratch copy. Never edit the reference tree."""
from pathlib import Path
import struct
import re
import shutil

providers=['lead/rng.lsrk']
header=Path('generate/imports').read_text()
# Source lines at the pin, including the declarations of the original weights.
sites=[
    ('action',73,91,'!w.slots.is_empty();depth>0;w.send;!self.unsent().is_empty();self.calls;!self.callees().is_empty();w.nav'),
    ('expr',177,184,'!calls.is_empty();!fields.is_empty()'),
    ('expr',367,370,'pinned;**inner==Ty::Num'),
    ('expr',383,394,'pinned;**elem==Ty::Str;**elem==Ty::Num'),
    ('expr',546,547,'self.formats'),
    ('view',270,278,'!self.actions.is_empty();depth>0;!self.children.is_empty()'),
    ('mod',374,382,'!t.press.is_empty();!t.inputs.is_empty();t.clock')
]
sites += [(name,i,i,'') for name,i in [
    ('nav',75),('root',58),('root',127),('ty',152),('ty',171),('ty',180),('view',28),
    ('mod',329),('expr',350),('expr',456),('expr',495),('expr',646),('expr',731)]]

def patch(folder, trace):
    for name in sorted(set(row[0] for row in sites)):
        file=folder/(name+'.rs')
        lines=file.read_text().splitlines(True)
        for k,(unit,a,b,flags) in reversed(list(enumerate(sites))):
            if name!=unit: continue
            block=''.join(lines[a-1:b])
            assert '.weighted(' in block,block
            at=block.index('match self')
            end=block.index(')',block.index('.weighted('))+1
            lhs=block[:at]
            init=''
            if k in [0,1,2,4,5,6]:
                end_init=lhs.index(';')+1
                init,lhs=lhs[:end_init],lhs[end_init:]
            args='|'.join(f'(u32::from({v})<<{i})' for i,v in enumerate(flags.split(';'))) if flags else '0'
            call=f'crate::dt_ffi::dt_gen_choice(&mut self.rng.0,{k},facts).unwrap() as usize'
            if trace:
                expr=block[at+6:end]
                call=f'''let before=self.rng.0; {init}
                    let expected={expr}; let after=self.rng.0;
                    self.rng.0=before;
                    let got=crate::choice(&mut self.rng.0,{k},facts);
                    assert_eq!((got,self.rng.0),(expected,after),"choice {k} facts {{facts}} seed {{before}}");
                    crate::record({k},facts,expected,before,after); expected'''
            lines[a-1:b]=[lhs+'match { let facts='+args+'; '+call+' }'+block[end:]]
        file.write_text(''.join(lines))
    reads=folder/'reads.rs'
    old=reads.read_text()
    adapter=Path('generate/oracle/names.rs').read_text()
    if trace:
        nav=folder/'nav.rs'
        source=nav.read_text()
        for call,code in [('self.num_lit()','1'),('self.expr(env, &t, 1, false)','if t==Ty::Num {2} else {3}')]:
            assert source.count(call)==1
            source=source.replace(call,'{ let before=self.rng.0; let v='+call+'; replied('+code+',before,self.rng.0,v) }')
        nav.write_text(source+Path('generate/oracle/nav_vectors.rs').read_text())
        reads.write_text(old+'\npub(super) fn original(s:&str)->Vec<String>{names(s)}\n'+adapter.replace('fn names(', 'pub(super) fn adapted(')+
            '\npub(super) fn check(s:&str){ assert_eq!(names(s), adapted(s),"{s:?}"); }\n')
    else:
        shutil.copyfile('generate/oracle/reads.rs',reads)
        shutil.copyfile('generate/oracle/nav.rs',folder/'nav.rs')
        root=folder/'mod.rs'
        code=root.read_text().replace('nav::TABLE','&nav::table()')
        for field in ['written','snapshots','reads','writes']:
            before='Vec<String>'
            after='Vec<u8>'
            if field in ('reads','writes'):
                before='std::collections::BTreeMap<String, Vec<String>>'
            if field=='writes':
                after='std::collections::BTreeMap<String, Vec<u8>>'
            assert code.count(field+': '+before)==1
            code=code.replace(field+': '+before,field+': '+after)
        root.write_text(code)
        action=folder/'action.rs'
        code=action.read_text()
        begin=code.index('for slot in self.writes.get')
        end=code.index('}',begin)+1
        action.write_text(code[:begin]+'self.join_written(self.writes.get(&callee.name).cloned().unwrap_or_default());'+code[end:])

def install(src,lib):
    patch(src/'gen',False)
    return lib

def reference(run,work,src,dest,info):
    shutil.copytree(src/'gen',work/'gen')
    shutil.copyfile(src/'rng.rs',work/'rng.rs')
    with (work/'rng.rs').open('a') as f:
        f.write('pub(crate) fn state(r:&mut Rng)->&mut u64 { &mut r.0 }')
    shutil.copytree(src/'gen',work/'candidate')
    for folder in [work/'gen',work/'candidate']:
        original=folder.name=='gen'
        patch(folder,original)
        path=folder/'mod.rs'
        s=path.read_text().replace('use crate::script::{Case, Event};','use crate::Event;').replace('#[cfg(test)]\nmod tests;','')
        s=s[:s.index('pub fn case(')]+s[s.index('/// Names and their types'):s.index('/// Text inputs')]
        s=s.replace('    fn new(seed:', '    pub(crate) fn new(seed:')
        s=s.replace('&mut self.rng.0','rng::state(&mut self.rng)').replace('self.rng.0','*rng::state(&mut self.rng)')
        path.write_text(s+(dest/('run.rs' if original else 'candidate.rs')).read_text())
        for file in folder.glob('*.rs'):
            if file==path: continue
            s=file.read_text().replace('&mut self.rng.0','crate::rng::state(&mut self.rng)').replace('self.rng.0','*crate::rng::state(&mut self.rng)')
            file.write_text(s)
    shutil.copyfile(dest/'main.rs',work/'main.rs')
    # Each fault uses the same adapter, skipping just one binding.
    abi=(work/'abi/unit.rs').read_text()
    faults=[]
    calls=['use super::bindings::ffi as k; use k::LaserError;']
    for name,args,ret in re.findall(r'pub fn dt_gen_(\w+)\(([^)]*)\) -> ([^\n{]+) \{',abi):
        values=', '.join(v.split(':')[0].strip() for v in args.split(','))
        default='false' if 'bool' in ret else '0'
        calls.append(f"""pub fn dt_gen_{name}({args}) -> {ret} {{
            if super::selected("{name}") {{
                if super::replace() {{
                    let _answer=k::dt_gen_{name}({values})?;
                    eprintln!("changed dt_gen_{name}");
                }}
                return Ok({default});
            }}
            k::dt_gen_{name}({values})
        }}""")
        faults.append(name)
    assert len(faults)==12
    (work/'dt_ffi.rs').write_text('\n'.join(calls))
    run('rustc','--cfg','test','--edition=2021','-O',work/'main.rs','-L',work,'-l','static=unit','-o',work/'ref')
    for fault in faults:
        run(work/'ref',fault,reject=b'assertion `left == right` failed')
        run(work/'ref',fault,'reply',reject=b'assertion `left == right` failed',witness=('changed dt_gen_'+fault).encode())
        assert run(work/'ref',fault,'substitute')==f'detected {fault}\n'.encode()
    info['rust_substitutions']=faults
    info['reply_controls']=faults
    out=run(work/'ref')
    first,out=out.split(b'\n',1)
    info['comparisons']=dict(zip(['programs','choices','names','read_sequences','navigation'],map(int,first.split())))
    assert min(info['comparisons'][k] for k in ['names','read_sequences','navigation'])>=1000000
    info['bypasses']=faults
    (work/'vectors.txt').write_bytes(out)

def nav_replay(data,literal):
    def prefix(raw):
        return struct.pack('<I',len(raw))+raw
    def frame(s):
        return prefix(bytes.fromhex(s))
    out=[Path('generate/oracle/nav_replay.lsrk').read_text()]
    statements=[]
    for row in data:
        if row.startswith('T '):
            out.append('pub fn test_dt_nav_table() -> u32:\n\treturn dt_nav_table_test('+literal(bytes.fromhex(row[2:]))+')')
        if row.startswith('D '):
            _,seed,finish,*entries=row.split()
            buf=b''
            for entry in entries:
                ty,name,expr,text=entry.split(':')
                buf+=bytes([int(ty)])+frame(name)+frame(expr)+frame(text)
            out.append(f'pub fn test_dt_nav_decl_{seed}() -> u32:\n\treturn dt_nav_decl_test(seed: {seed}, finish: {finish}, data: {literal(buf)})')
        if row.startswith('V '):
            _,seed,finish,pad,nav,text,*responses=row.split()
            buf=struct.pack('<QQ',int(seed),int(finish))+frame(pad[1:])+frame(nav)+frame(text)
            for response in responses:
                kind,before,after,arg=response.split(':')
                buf+=struct.pack('<BQQ',int(kind),int(before),int(after))+frame(arg)
            statements.append(prefix(buf))
    assert len(statements)==512 and len(out)==18
    for i in range(0,len(statements),32):
        buf=b''.join(statements[i:i+32])
        out.append(f'pub fn test_dt_nav_stmts_{i}() -> u32:\n\treturn dt_nav_batch({literal(buf)})')
    return out

def replay(data,literal):
    choices=[]
    scans=[]
    states=[]
    for row in data:
        if row.startswith(('V ','D ','T ')): continue
        if row.startswith('R'):
            states.append(row.split()[1:])
        elif row.startswith('C'):
            choices.append(struct.pack('<IIIQQ',*map(int,row.split()[1:])))
        else:
            _,text,*out=row.split()
            scans.append((bytes.fromhex(text[1:]),[bytes.fromhex(s) for s in out]))
    out=['''fn dt_gen_word(s: Slice[u8], i: u32) -> u64:
	return (as_u64(s.read_u32_le(i+4))<<32)|as_u64(s.read_u32_le(i))
fn dt_gen_replay(s: Slice[u8]) -> u32:
	facets no_gc, fuel
	for i in 0..<s.len/28:
		let p=i*28
		var state=dt_gen_word(s:, i: p+12)
		let r=dt_gen_choice(edit state:, kind: s.read_u32_le(p), facts: s.read_u32_le(p+4))
		if r!=s.read_u32_le(p+8) or state!=dt_gen_word(s:, i: p+20): return i+1
	return 0''']
    for i in range(0,len(choices),128):
        out.append(f'pub fn test_dt_gen_{i}() -> u32:\n\treturn dt_gen_replay({literal(b"".join(choices[i:i+128]))})')
    for i,(raw,words) in enumerate(scans):
        out.extend([f'pub fn test_dt_gen_name_{i}() -> u32:',f'\tlet s={literal(raw)}',
            f'\tvar spans: FixedArray[u64,{max(1,len(raw))}]=fixed_new()',
            f'\tif dt_gen_names(s:, edit spans: spans.as_mut_slice())!={len(words)}: return 1'])
        for j,w in enumerate(words):
            out.append(f'\tif as_u32(spans[{j}])!={len(w)} or not s.eq_at(as_u32(spans[{j}]>>32),{literal(w)}): return {j+2}')
        out.append('\treturn 0')
    out.append('''pub fn test_dt_gen_invalid() -> u32:
	var spans: FixedArray[u64,1]=fixed_new()
	if dt_gen_names(s: b"\\xff", edit spans: spans.as_mut_slice())!=0xffffffff: return 1
	return 0''')
    out.append(Path('generate/oracle/reads_replay.lsrk').read_text())
    keys='text slot arm key path pad shown extra bindings writes saved reads'.split()
    assert len(states)==12
    for i,(bypass,stale,*values) in enumerate(states):
        assert len(values)==len(keys)
        args=[k+': '+literal(bytes.fromhex(v[1:])) for k,v in zip(keys,values)]
        args.extend([k+': '+['false','true'][int(v)] for k,v in [('bypass',bypass),('stale',stale)]])
        out.append(f'pub fn test_dt_gen_read_{i}() -> u32:\n\treturn dt_gen_state('+', '.join(args)+')')
    out.extend(nav_replay(data,literal))
    return '\n'.join(out)

faults=[('b"routes nav:', 'b"routes van:'),('i>2 and not dt_rng_chance','i>1 and not dt_rng_chance'),
        ('job[4]=2','job[4]=1'),('job[1]=7','job[1]=6'),('s.len==3 and s.eq_at','s.len==5 and s.eq_at'),
        ('if not dt_gen_emit(edit dst:, edit at:, text: b").length > 40','if not dt_gen_emit(edit dst:, edit at:, text: b").length > 41'),('item/%7e','item/%7f'),('b"navUrls"','b"navURLx"'),
        ('not bypass and dt_gen_stale','bypass and dt_gen_stale'),
        ('while dot<path.len and path[dot]!=46:\n\t\tdot+=1\n\tlet root=path.take(dot)','while dot<path.len and path[dot]==46:\n\t\tdot+=1\n\tlet root=path.take(dot)'),('b"Was = "','b"Was : "'),('used=0','used=1'),
        ('if k.len==name.len','if k.len!=name.len'),
        ('let more=dt_gen_lookup(table:, name: word)','let more=dt_strings_new(0)'),
        ('if dt_strings_find(data: written, rows: writes, value: s)!=','if dt_strings_find(data: written, rows: writes, value: s)=='),
        ('part: DtStrings(start: 0, end: arm.len)','part: DtStrings(start: 0, end: 0)'),
        ('n<weight','n<=weight'),('facts&12','facts&8'),('facts&48','facts&32'),
        ('b*28','b*24'),('699|','703|'),('x>=65','x>65'),('x<=57','x<57'),
        ('s.len-end>=3','s.len-end>4'),('end-i!=3','end-i==3'),('s[i-1]!=46','s[i-1]==46'),
        ('if base_whitespace','if not base_whitespace'),('if base_validate(s)!=','if base_validate(s)==')]
