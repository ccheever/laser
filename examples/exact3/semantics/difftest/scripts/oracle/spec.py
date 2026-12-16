from pathlib import Path
import re,struct

def parts(src):
    for name,file,start,end in [
        ('clock','settle','    pub fn advance(', 'pub(crate) fn expand('),
        ('kind','script','fn delivered_kind(', '/// The parser'),
        ('holds','script','pub(crate) fn state_holds(', '#[cfg(test)]'),
        ('launch','launch','pub(crate) fn facts(', 'fn resolve(')]:
        path=src/(file+'.rs')
        s=path.read_text()
        yield name,path,s[s.index(start):s.index(end,s.index(start))],Path('scripts/oracle',name+'.rs').read_text()

def install(src,lib):
    for name,path,old,new in parts(src):
        path.write_text(path.read_text().replace(old,new+'\n'))
    return lib

def reference(run,work,src,dest,info):
    code=(dest/'probe.rs').read_text()
    syntax=(src.parents[2]/'contract/syntax/src/test_steps.rs').read_text()
    code+='mod contract_syntax {\n'+syntax[syntax.index('#[derive'):syntax.index('// Each family')]+'}\n'
    prop=(src/'property.rs').read_text()
    code+='mod property {\n'+prop[prop.index('pub(crate) fn number('):prop.index('pub(crate) fn changed(')]+'}\n'
    code+='mod script {pub(crate) use crate::adapt::dt_lines;}\n'
    settle=(src/'settle.rs').read_text()
    head=settle[settle.index('#[derive(Default)]'):settle.index('    pub fn advance(')]
    head+='fn end(&self)->u64{self.cursor} fn new(cursor:u64)->Self{Self{cursor}}\n'
    head=head.replace('fn end','pub(super) fn end').replace('fn new','pub(super) fn new')
    import substitute
    replacements={
        'advance':('(self.cursor,driver.clone())', """
            let (cursor,previous)=_saved;
            let mut clock=stock::MutationClock::new(cursor);
            *driver=previous;
            let output=clock.advance(driver);
            self.cursor=clock.end();
            output
        """),
        'delivered':'stock::delivered(lines)',
        'delivered_kind':'stock::delivered_kind(kind)',
        'facts':'stock::facts(epoch,zone)',
        'state_holds':'stock::state_holds(got,comparison,values)',
    }
    entries=list(replacements)
    for label in ('stock','adapt'):
        body=head+''.join(old if label=='stock' else new for _,_,old,new in parts(src))
        body=body.replace('fn delivered_kind(', 'pub(super) fn delivered_kind(')
        if label=='adapt':
            for n in entries:
                at=body.index('{',body.index('fn '+n+'('))+1
                val='Ok(Default::default())' if n=='facts' else 'Default::default()'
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
    (work/'vectors.txt').write_bytes(b'\n'.join(line.rstrip() for line in data.splitlines())+b'\n')
    info.update(comparisons=dict(holds=count,number=count,delivered=count,kind=count,launch=count,clocks=(count+99)//100),bypasses=entries)

def replay(data,literal):
    code=[Path('scripts/oracle/replay.lsrk').read_text()]
    decode=lambda x:bytes.fromhex(x[1:])
    # All lengths below are sized to these replay fixtures.
    def columns(values):
        raw=b''
        ends=b''
        for x in values:
            raw+=x
            ends+=struct.pack('<I',len(raw))
        return literal(raw),literal(ends)
    keys=[]
    tests=[]
    for row in data:
        kind,*fields=row.split()
        if kind=='S':
            s,mode,held,delivered,known,ok,bits,*values=fields
            text,ends=columns(map(decode,values))
            tests.append(f'dt_sc_test(present: {str(s!="-").lower()}, s: {literal(decode(s))}, mode: {mode}, text: {text}, ends: {ends}, held: {held}, delivered: {delivered}, known: {known}, ok: {ok}, bits: {bits})')
        elif kind=='C':
            start,end,bounded,n,*pending=fields
            raw=b''.join(struct.pack('<Q',int(p)) for p in pending)
            tests.append(f'dt_sc_clock(start: {start}, end: {end}, bounded: {bounded}, count: {n}, pending: {literal(raw)})')
        else:
            e,z,a,b=fields
            key=(decode(a),decode(b))
            text,ends=columns(k for pair in keys for k in pair)
            if e==z=='-': status=0
            else:
                if key not in keys: keys.append(key)
                status=keys.index(key)+1
            tests.append(f'dt_sc_cache(e: {str(e!="-").lower()}, z: {str(z!="-").lower()}, epoch: {literal(decode(e))}, zone: {literal(decode(z))}, text: {text}, ends: {ends}, status: {status}, a: {literal(key[0])}, b: {literal(key[1])})')
    for i in range(0,len(tests),8):
        code.append(f'pub fn test_dt_sc_{i}() -> u32:')
        for j,t in enumerate(tests[i:i+8]):
            code.append(f'\tif not {t}: return {i+j+1}')
        code.append('\treturn 0')
    return '\n'.join(code)

faults=[('s.len!=17','s.len!=16'),('s[1]==43','s[1]==45'),('d==16','d==15'),('mode<2','mode<1'),
('f64_from_bits(x)>=','f64_from_bits(x)>'),('f64_from_bits(x)<=','f64_from_bits(x)<'),
('b"ExpectMediaSessionAction"','b"ExpectMediaSessionActioN"'),('end-start>=12','end-start>12'),
('steps>=16','steps>=15'),('requests>cursor','requests>=cursor'),('cursor=requests','cursor=old'),
('key[n+2]=67','key[n+2]=68'),('if same: return k+1','if same: return k+2')]
faults.extend([('end<start or end>values.len','end<start and end>values.len'),
               ('if ends[0]>values.len: return false','if ends[0]>values.len: return true')])
