"""Insert probes at decisions in a scratch copy. Never edit the reference tree."""
from pathlib import Path
import struct
import shutil

providers=['lead/rng.lsrk']
header='from "text.lsrk" import base_scalar, base_whitespace, base_validate'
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
    fn=old.index('fn names(')
    adapter=Path('generate/oracle/names.rs').read_text()
    if trace:
        reads.write_text(old+'\npub(super) fn original(s:&str)->Vec<String>{names(s)}\n'+adapter.replace('fn names(', 'pub(super) fn adapted(')+
            '\npub(super) fn check(s:&str){ assert_eq!(names(s), adapted(s),"{s:?}"); }\n')
    else:
        reads.write_text(old[:fn]+adapter)

def install(src,lib):
    patch(src/'gen',False)
    return lib

def reference(run,work,src,dest,info):
    shutil.copytree(src/'gen',work/'gen')
    shutil.copyfile(src/'rng.rs',work/'rng.rs')
    with (work/'rng.rs').open('a') as f:
        f.write('pub(crate) fn state(r:&mut Rng)->&mut u64 { &mut r.0 }')
    patch(work/'gen',True)
    path=work/'gen/mod.rs'
    s=path.read_text().replace('use crate::script::{Case, Event};','use crate::Event;').replace('#[cfg(test)]\nmod tests;','')
    s=s[:s.index('pub fn case(')]+s[s.index('/// Names and their types'):s.index('/// Text inputs')]
    s=s.replace('&mut self.rng.0','rng::state(&mut self.rng)').replace('self.rng.0','*rng::state(&mut self.rng)')
    path.write_text(s+(dest/'run.rs').read_text())
    for file in (work/'gen').glob('*.rs'):
        if file==path: continue
        s=file.read_text().replace('&mut self.rng.0','crate::rng::state(&mut self.rng)').replace('self.rng.0','*crate::rng::state(&mut self.rng)')
        file.write_text(s)
    shutil.copyfile(dest/'main.rs',work/'main.rs')
    run('rustc','--cfg','test','--edition=2021','-O',work/'main.rs','-L',work,'-l','static=unit','-o',work/'ref')
    for fault in ['choice','names']:
        run(work/'ref',fault,reject=b'assertion `left == right` failed')
    out=run(work/'ref')
    first,out=out.split(b'\n',1)
    info['comparisons']=dict(zip(['programs','choices','names'],map(int,first.split())))
    assert info['comparisons']['names']>=1000000
    info['bypasses']=['choice','names']
    (work/'vectors.txt').write_bytes(out)

def replay(data,literal):
    choices=[]
    scans=[]
    for row in data:
        if row.startswith('C'):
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
    return '\n'.join(out)

faults=[('n<weight','n<=weight'),('facts&12','facts&8'),('facts&48','facts&32'),
        ('b*28','b*24'),('699|','703|'),('x>=65','x>65'),('x<=57','x<57'),
        ('s.len-end>=3','s.len-end>4'),('end-i!=3','end-i==3'),('s[i-1]!=46','s[i-1]==46'),
        ('if base_whitespace','if not base_whitespace'),('if base_validate(s)!=','if base_validate(s)==')]
