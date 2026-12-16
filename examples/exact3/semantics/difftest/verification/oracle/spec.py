from pathlib import Path
from rustlib import libraries
import struct
header='''from "text.lsrk" import base_validate
from "radix.lsrk" import base_padded, base_nibble'''
providers=['compare/gate.lsrk','lead/rng.lsrk']+['vendor/num/'+s+'.lsrk' for s in 'records decimal writer digits text utf8 js'.split()]

def parts(src):
    for name,file,start,end in [
        ('files','verify','fn test_files(', '/// Where a divergence'),
        ('readable','verify','fn readable(', '/// The Lean checker'),
        ('names','receipt','fn names(', ''),
        ('command','receipt','        let mut command = format!(', '        println!("verify receipt'),
        ('draw','walk','        let authored = self.authored.get', '\n    }\n}'),
        ('walk','walk','        let presses:', '        let input = matches!')]:
        path=src/(file+'.rs')
        s=path.read_text()
        i=s.index(start)
        yield name,path,s[i:s.index(end,i) if end else len(s)],Path('verification/oracle',name+'.rs').read_text()

def install(src,lib):
    for name,path,old,new in parts(src):
        path.write_text(path.read_text().replace(old,new+'\n'))
    return lib

def reference(run,work,src,dest,info):
    code=(dest/'probe.rs').read_text()
    s=Path('scripts/oracle/holds.rs').read_text()
    code+='mod script {'+s[:s.index('pub(crate) fn state_holds')]+'}\n'
    core=(src.parents[2]/'engine/core-eval/src/lib.rs').read_text()
    start=core.index('pub fn format_number(')
    code+='mod exact_core_eval {'+core[start:core.index('\n}',start)+2]+'}\n'
    import substitute
    replacements={
        'test_files':'stock::test_files(file)',
        'readable':'stock::readable(line)',
        'names':'stock::names(values)',
        'command':'stock::Receipt{file:self.file,seed:self.seed}.command(o)',
        'choose':'stock::choose(mask,steps,seed,visit)',
        'draw':('rng.clone()', '*rng=_saved;stock::Inputs::fixture().draw(id,visit,rng)'),
    }
    entries=list(replacements)
    for label in ('stock','adapt'):
        f={k:(s if label=='stock' else a) for k,_,s,a in parts(src)}
        body=f['files']+f['readable']+f['names']
        body+="""
struct Receipt<'a>{pub file:&'a str,pub seed:u64}
impl Receipt<'_> {
    fn command(&self,o:&Options)->String {
"""+f['command']+"""
        command
    }
}
struct Inputs{authored:BTreeMap<String,Vec<String>>, literals:Vec<String>}
impl Inputs {
    pub fn fixture()->Self {
        let mut authored=BTreeMap::new();
        for name in (0..10).map(|k|k.to_string()).chain(["x".to_string()]) {
            authored.insert(name,vec!["a0".into(),"a1".into()]);
        }
        Self{authored,literals:vec!["l0".into(),"l1".into()]}
    }
    fn draw(&self,id:&str,visit:usize,rng:&mut Rng)->String{
"""+f['draw']+"""
    }
}
fn choose(mask:&[u8],steps:usize,seed:u64,visit:usize)->(Event,u64){
    let controls:Vec<_>=mask.iter().enumerate().map(|(i,f)|Control{id:i.to_string(),press:(f&1!=0).then_some(()),input:(f&2!=0).then_some(())}).collect();
    let mut tapped:BTreeSet<_>=mask.iter().enumerate().filter(|(_,f)| *f&4!=0).map(|(i,_)|i.to_string()).collect();
    let mut visits:BTreeMap<_,_>=controls.iter().map(|c|(c.id.clone(),visit)).collect();
    let inputs=Inputs::fixture();
    let added=0;
    let interval=123.;
    let mut rng=Rng::new(seed);
"""+f['walk']+"""
    (event,rng.0)
}
"""
        body=body.replace('std::fs::read_dir','listing').replace('struct Receipt','pub struct Receipt').replace('struct Inputs','pub struct Inputs')
        for n in entries:
            if label=='adapt':
                at=body.index('{',body.index('fn '+n+'('))+1
                val='(Event::Clock(-1.),0)' if n=='choose' else 'Default::default()'
                body=body[:at]+f'if skip("{n}"){{return {val};}}'+body[at:]
            body=body.replace('fn '+n+'(', 'pub(super) fn '+n+'(')
        code+='mod '+label+' {use super::*;\n'+body+'}\n'
    (work/'rng.rs').write_text((src/'rng.rs').read_text().replace('struct Rng(u64)','struct Rng(pub u64)'))
    (work/'main.rs').write_text(substitute.instrument(code,replacements))
    flags=libraries(run,src,'exact-num')
    (work/'args').write_text('\n'.join(flags)+'\n')
    run('rustc','--edition=2021','-Cpanic=abort','-O',work/'main.rs','-L',work,'-l','static=unit','@'+str(work/'args'),'-o',work/'ref')
    for fault in entries: run(work/'ref',fault,reject=b'assertion `left == right` failed')
    substitute.check(run,work,entries,info)
    data,count=run(work/'ref').rsplit(b'COUNT ',1)
    count=int(count)
    assert count>=1000000
    (work/'vectors.txt').write_bytes(b'\n'.join(l.rstrip() for l in data.splitlines())+b'\n')
    info.update(comparisons=dict(test_files=count,readable=count,names=count,command=count,walk=count),bypasses=entries)

def replay(data,literal):
    code=[Path('verification/oracle/replay.lsrk').read_text()]
    decode=lambda s:bytes.fromhex(s[1:])
    lit=lambda s:literal(decode(s))
    def pack(parts):
        raw=b''
        ends=b''
        for x in parts:
            raw+=decode(x)
            ends+=struct.pack('<I',len(raw))
        return literal(raw),literal(ends)
    for i,line in enumerate(data):
        if i%6==0:
            if i: code.append('\treturn 0')
            code.append(f'pub fn test_dt_check_{i}() -> u32:')
        kind,*f=line.split()
        if kind=='C':
            w,t,s,c,r,y,path,m,expected=f
            test=f'dt_vf_cmd(w: {w}, t: {t}, s: {s}, c: {c}, r: {r}, y: {y}, path: {lit(path)}, present: {str(m!="-").lower()}, m: {lit(m)}, want: {lit(expected)})'
        if kind=='W':
            mask,steps,seed,choice,after,visit,d=f
            test=f'dt_vf_walk(mask: {lit(mask)}, steps: {steps}, seed: {seed}, choice: {choice}, after: {after}, visit: {visit}, d: {d})'
        if kind=='R': test=f'dt_vf_read(s: {lit(f[0])}, want: {lit(f[1])})'
        if kind=='N':
            raw,ends=pack(f[1:])
            test=f'dt_vf_names(text: {raw}, ends: {ends}, want: {lit(f[0])})'
        if kind=='F':
            sep=f.index('|')
            raw,ends=pack(f[2:sep])
            want,offsets=pack(f[sep+1:])
            test=f'dt_vf_files(name: {lit(f[0])}, own: {lit(f[1])}, raw: {raw}, ends: {ends}, want: {want}, offsets: {offsets})'
        code.append(f'\tif not {test}: return {i+1}')
    return '\n'.join(code)+'\n\treturn 0'
faults=[('remaining>=2 and presses','remaining>2 and presses'),('n=fresh','n=presses'),
        ('r>=a+b','r>a+b'),('index<literals','index<=literals'),('visit<authored','visit<=authored'),
        ('name.len==12','name.len==11'),('path.len<14','path.len<=14'),
        ('base_validate(path)!=','base_validate(path)=='),('line.len-p>=17','line.len-p>17'),
        ('p==first or not dt_verify_alnum','p==first or dt_verify_alnum'),
        ('if s[i]==39','if s[i]==38'),('b" --runner-only"','b" --runner-off"'),
        ('b" --prove "','b" --Prove "'),('if ends.len==0: return num_bytes','if ends.len==1: return num_bytes')]
