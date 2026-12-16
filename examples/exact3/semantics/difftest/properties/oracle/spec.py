from pathlib import Path
import struct

header='''from "shared.lsrk" import DtFinding
from "text.lsrk" import base_validate, base_find, base_compare, base_scalar, base_whitespace'''
providers=['scripts/script.lsrk','lead/census.lsrk']

def parts(src):
    for name,file,start,end in [
        ('step','property',"    pub(crate) fn new(lines:",'    pub(crate) fn value('),
        ('action','finding','pub(crate) fn action_of(', 'pub(crate) fn store('),
        ('frame','suggest','        for (i, step) in steps.iter().enumerate().skip(1)', '\n    }\n\n    fn frame('),
        ('number','property','pub(crate) fn number(', 'pub(crate) fn changed(')]:
        path=src/(file+'.rs')
        s=path.read_text()
        yield name,path,s[s.index(start):s.index(end,s.index(start))],Path('properties/oracle',name+'.rs').read_text()

def install(src,lib):
    for name,path,old,new in parts(src):
        s=path.read_text().replace(old,new)
        if name=='step':
            s=s.replace('pub(crate) omitted: bool,','pub(crate) omitted: bool,\n    pub(crate) flags:u32,')
        path.write_text(s)
    return lib

def reference(run,work,src,dest,info):
    code=(dest/'probe.rs').read_text()
    omitted=next(l for l in (src/'observe.rs').read_text().splitlines() if l.startswith('pub const OMITTED_COMMIT:'))
    code+='mod observe {'+omitted+'}\n'
    s=Path('scripts/oracle/holds.rs').read_text()
    code+='mod script {'+s[:s.index('pub(crate) fn state_holds')]+'}\n'
    prop=(src/'property.rs').read_text()
    head=prop[prop.index('pub(crate) struct Step'):prop.index('    pub(crate) fn new(lines:')]
    import substitute
    replacements={
        'new':"""
            let s=stock::Step::new(lines);
            let flags=crate::flags(&s);
            Self{lines,label:s.label,ran:s.ran,config:s.config,omitted:s.omitted,flags}
        """,
        'input':'stock::Step::new(self.lines).input()',
        'clock':"""
            let prev=previous.map(|s|stock::Step::new(s.lines));
            stock::Step::new(self.lines).clock(prev.as_ref())
        """,
        'action_of':'stock::action_of(line)',
        'number':'stock::number(value)',
        'run':"""
            let orig:Vec<_>=steps.iter().map(|s|stock::Step::new(s.lines)).collect();
            let mut frames=stock::Frames::default();
            frames.run(&orig);
            self.0=frames.0;
        """,
    }
    entries=list(replacements)
    for label in ('stock','adapt'):
        body=head
        methods={k:(o if label=='stock' else a) for k,_,o,a in parts(src)}
        body+=methods['step']+'}\n'+methods['action']+methods['number']
        body+='''#[derive(Default)] pub struct Frames(pub Vec<(usize,String)>,usize);
impl Frames {
    fn frame(&mut self, action:&str,_:&Step,_:&Step){self.0.push((self.1,action.into()));}
    pub fn run(&mut self,steps:&[Step]){
'''+methods['frame'].replace('.enumerate().skip(1) {','.enumerate().skip(1) { self.1=i;')+'\n}}\n'
        if label=='adapt':
            body=body.replace('pub(crate) omitted: bool,','pub(crate) omitted: bool, pub(crate) flags:u32,')
            for n in entries:
                at=body.index('{',body.index('fn '+n+'('))+1
                val={'new':'Self{lines,label:"",ran:vec![],config:false,omitted:false,flags:0}', 'run':'()'}.get(n,'Default::default()')
                body=body[:at]+f'if skip("{n}"){{return {val};}}'+body[at:]
        code+='mod '+label+' {use super::*;\n'+body+'}\n'
    (work/'rng.rs').write_bytes((src/'rng.rs').read_bytes())
    (work/'main.rs').write_text(substitute.instrument(code,replacements))
    run('rustc','--edition=2021','-O',work/'main.rs','-L',work,'-l','static=unit','-o',work/'ref')
    for fault in entries: run(work/'ref',fault,reject=b'assertion `left == right` failed')
    substitute.check(run,work,entries,info)
    data,count=run(work/'ref').rsplit(b'COUNT ',1)
    count=int(count)
    assert count>=1000000
    (work/'vectors.txt').write_bytes(b'\n'.join(dict.fromkeys(l.rstrip() for l in data.splitlines()))+b'\n')
    info.update(comparisons=dict(steps=count,frames=count,number_min=count,action_min=count),bypasses=entries)

def replay(data,literal):
    code=[Path('properties/oracle/replay.lsrk').read_text()]
    decode=lambda x:bytes.fromhex(x[1:])
    for i,line in enumerate(data):
        if i%6==0:
            if i: code.append('\treturn 0')
            code.append(f'pub fn test_dt_prop_{i}() -> u32:')
        if line.startswith('A'):
            _,s,action,bits=line.split()
            call=f'dt_prop_single(s: {literal(decode(s))}, action: {literal(decode(action))}, num: {str(bits!="-").lower()}, bits: {0 if bits=="-" else bits})'
        else:
            left,right=line.split('|')
            _,prev,flags,nxt,clock,frame,*spans=left.split()
            raw=b''
            ends=b''
            for x in right.split():
                raw+=decode(x)
                ends+=struct.pack('<I',len(raw))
            expected=b''.join(struct.pack('<Q',int(p)) for p in spans)
            call=f'dt_prop_compare(text: {literal(raw)}, ends: {literal(ends)}, expected: {literal(expected)}, prev: {prev}, flags: {flags}, next: {nxt}, clock: {clock}, frame: {frame})'
        code.append(f'\tif not {call}: return {i+1}')
    return '\n'.join(code)+'\n\treturn 0'
faults=[('word: b"ran "): return 0','word: b"ran!"): return 0'),
        ('n!=1: flags','n==1: flags'),('i==0 and dt_census_has','i!=0 and dt_census_has'),
        ('return dt_census_has(s:, word: b"view ")','return dt_census_has(s:, word: b"views ")'),
        ('(current&3)!=1','(current&3)==1'),('(next&147)','(next&145)'),('(previous&36)!=36','(previous&36)==36'),
        ('(current&64)==0','(current&64)!=0'),('span: k, word: b"queue"):', 'span: k, word: b"queues"):'),
        ('word: b"ok"):', 'word: b"okay"):'),('as_u32(r>>32)==line.len','as_u32(r>>32)!=line.len')]
