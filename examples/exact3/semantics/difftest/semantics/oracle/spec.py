from pathlib import Path
from rustlib import libraries
import struct
header='from "radix.lsrk" import base_padded'
providers=['lead/rng.lsrk']

def parts(src):
    for name,file,start,end in [
        ('generate','arith','fn operand(', '/// Numerals at the grammar'),
        ('canon','arith','fn canon(', '/// One case:'),
        ('types','types','fn applies(', 'fn describe('),
        ('digest','leanrun','impl Default for Digest', '/// Where a case'),
        ('split','leanrun','    let mut results: Vec<Vec<String>> = Vec::new();','\n}\n\n/// Run a generated module')]:
        path=src/(file+'.rs')
        s=path.read_text()
        yield name,path,s[s.index(start):s.index(end,s.index(start))],Path('semantics/oracle',name+'.rs').read_text()

def install(src,lib):
    for name,path,old,new in parts(src):
        path.write_text(path.read_text().replace(old,new+'\n'))
    return lib

def reference(run,work,src,dest,info):
    code=(dest/'probe.rs').read_text()
    s=Path('scripts/oracle/holds.rs').read_text()
    code+='mod script {'+s[:s.index('pub(crate) fn state_holds')]+'}\n'
    types=(src/'types.rs').read_text()
    code+=types[types.index('/// How a mutant'):types.index('/// Visit every expression')]
    arith=(src/'arith.rs').read_text()
    code+=arith[arith.index('const EDGES'):arith.index('/// One operand.')]
    import substitute
    replacements={
        'operand':('rng.clone()', '*rng=_saved;stock::operand(rng)'),
        'pair':('rng.clone()', '*rng=_saved;stock::pair(rng)'),
        'natural':('rng.clone()', '*rng=_saved;stock::natural(rng)'),
        'canon':'stock::canon(x)',
        'applies':'stock::applies(kind,e,role)',
        'other_literal':('rng.clone()', '*rng=_saved;stock::other_literal(e,rng)'),
        'default':'let d=stock::Digest::default();Self(d.0,d.1)',
        'add':('stock::Digest(self.0,self.1)', 'let mut d=_saved;d.add(bytes);*self=Self(d.0,d.1);'),
        'hex':'stock::Digest(self.0,self.1).hex()',
        'split':('text.clone()', 'stock::split(_saved,cases,tag)'),
    }
    entries=list(replacements)
    for label in ('stock','adapt'):
        body='#[derive(Clone,Copy)] pub(super) struct Digest(pub u64,pub u64);\n'
        for name,_,old,new in parts(src):
            s=old if label=='stock' else new
            if name=='split': s='fn split(text:Vec<String>,cases:&[()],tag:&str)->Result<Vec<Vec<String>>,String>{\n'+s+'\n}\n'
            body+=s
        for n in entries+(['dt_expr'] if label=='adapt' else []):
            if n!='default':
                body=body.replace('fn '+n+'(', 'pub(super) fn '+n+'(')
            if label=='adapt' and n in entries:
                at=body.index('{',body.index('fn '+n+'('))+1
                val={'default':'Self(0,0)','other_literal':'Expr::None(e.span())','split':'Err("skipped".into())'}.get(n,'Default::default()')
                body=body[:at]+f'if skip("{n}"){{return {val};}}'+body[at:]
        code+='mod '+label+' {use super::*;\n'+body+'}\n'
    (work/'rng.rs').write_text((src/'rng.rs').read_text().replace('struct Rng(u64)','struct Rng(pub u64)'))
    (work/'main.rs').write_text(substitute.instrument(code,replacements))
    flags=libraries(run,src,'contract-syntax')
    (work/'args').write_text('\n'.join(flags)+'\n')
    run('rustc','--edition=2021','-Cpanic=abort','-O',work/'main.rs','-L',work,'-l','static=unit','@'+str(work/'args'),'-o',work/'ref')
    for fault in entries: run(work/'ref',fault,reject=b'assertion `left == right` failed')
    substitute.check(run,work,entries,info)
    data,count=run(work/'ref').rsplit(b'COUNT ',1)
    count=int(count)
    assert count>=1000000
    (work/'vectors.txt').write_bytes(b'\n'.join(l.rstrip() for l in data.splitlines())+b'\n')
    info.update(comparisons=dict(operand=count,pair=count,natural=count,digest=count,split=count,applies=data.count(b'\nT ')+int(data.startswith(b'T ')),literals=data.count(b'\nL ')),bypasses=entries)

def replay(data,literal):
    code=[Path('semantics/oracle/replay.lsrk').read_text()]
    rows=[[],[],[]]
    extra=[]
    for line in data:
        kind,*f=line.split()
        if kind=='R': rows[0].append(struct.pack('<6Q',*map(int,f)))
        if kind=='T': rows[1].append(struct.pack('<5I',*map(int,f[:4]),f[4]=='true'))
        if kind=='L': rows[2].append(struct.pack('<QIIQ',*map(int,f)))
        if kind=='D':
            a,b,s,u,v,h=f
            extra.append(f'dt_trial_digest(first: {str(not extra).lower()}, a: {a}, b: {b}, bytes: {literal(bytes.fromhex(s[1:]))}, u: {u}, v: {v}, hex: {literal(h.encode())})')
        if kind=='S':
            count,n,*fields=f
            at=fields.index('|')
            raw=b''
            ids=b''
            assert len(fields)==2*at+1
            for i,s in enumerate(fields[:at]):
                raw+=bytes.fromhex(s[1:])
                ids+=struct.pack('<II',len(raw),int(fields[at+i+1]))
            extra.append(f'dt_trial_cases(text: {literal(raw)}, ids: {literal(ids)}, expected: {count}, actual: {n})')
    for k,stream in enumerate(rows):
        for i in range(0,len(stream),96):
            s=literal(b''.join(stream[i:i+96]))
            code.append(f'pub fn test_dt_trial_{k}_{i}() -> u32:\n\treturn dt_trial_rows(rows: {s}, kind: {k})')
    for i in range(0,len(extra),6):
        code.append(f'pub fn test_dt_trial_lines_{i}() -> u32:')
        for j,test in enumerate(extra[i:i+6]): code.append(f'\tif not {test}: return {i+j+1}')
        code.append('\treturn 0')
    return '\n'.join(code)

faults=[('k<2:','k<1:'),('2046-e','2045-e'),('x*dt_arith_pow(e-30)','x*dt_arith_pow(e-29)'),
        ('n: 120)-%60','n: 120)-%59'),('shift=53+','shift=52+'),('>0x7ff0000000000000','>=0x7ff0000000000000'),
        ('role!=2','role==2'),('if x>=skip','if x>skip'),('if tag==4: skip=2','if tag==4: skip=1'),
        ('0x6c62272e07bb0142','0x6c62272e07bb0143'),('right^255','right^254'),('at: as_u32(mid)','at: as_u32(mid)-1'),
        ('end-start>=6','end-start>6'),('as_u64(count)==expected','as_u64(count)!=expected')]
