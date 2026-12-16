"""Lower a limited subset of K into Rust const fn for declaration sites.

The Rust ABI is not const-callable. Keep calls positional, preserve
evaluation order and translate the counted loops with a frozen end.
Only used for a small closed set of joined functions.
"""
import re
from pathlib import Path

def lower(body):
    out=[]
    depth=0
    def emit(line):
        out.append(line)
    def expr(s):
        s=s.replace('edit ','').replace('s.eq_at(at,token)', 'equal_at(s,at,token)')
        s=s.replace('as_u32(', 'as_u32!(')
        s=s.replace(' and ',' && ').replace(' or ',' || ').replace('not ','!')
        s=re.sub(r'\b(?:edit )?(\w+): (?=[^,)])','',s)
        s=re.sub(r'\b(\w+):(?=[,)])',r'\1',s)
        s=re.sub(r'(\w+)\.len\b',r'(\1.len() as u32)',s)
        s=re.sub(r'(\w+)\.take\((\w+)\)',r'\1.split_at(\2 as usize).0',s)
        s=re.sub(r'(\w+)\[([^\]]+)\]',r'\1[(\2) as usize]',s)
        return s.replace('f32_to_bits(', 'f32::to_bits(').replace('f32_from_bits(', 'f32::from_bits(')
    for line in body.splitlines():
        s=line.strip()
        if not s or s.startswith(('//','@','facets ')): continue
        d=line.count('\t',0,len(line)-len(line.lstrip()))
        while depth>d:
            emit('}')
            depth-=1
        if d==0:
            s=s.removeprefix('pub ').removesuffix(':')
            s=re.sub(r'edit (\w+): Slice\[(\w+)\]',r'\1: &mut [\2]',s)
            s=re.sub(r'Slice\[(\w+)\]',r'&[\1]',s)
            emit('pub const '+s+' {')
            depth=1
            continue
        if s.startswith('for '):
            var,lo,hi=re.fullmatch(r'for (\w+) in (.*)\.\.<(.*):',s).groups()
            emit(f'let mut cursor{d}:u32={expr(lo)}; let limit{d}={expr(hi)};')
            emit(f'while cursor{d}<limit{d} {{ let {var}=cursor{d}; cursor{d}+=1;')
            depth+=1
        elif s.startswith(('if ','else:','while ')):
            level=0
            for i,c in enumerate(s):
                if c=='(':
                    level+=1
                elif c==')':
                    level-=1
                if c==':' and level==0: break
            cond,tail=s[:i],s[i+1:].strip()
            emit(expr(cond)+' {')
            if tail: emit(expr(tail)+'; }')
            else: depth+=1
        else:
            if s.startswith(('var ','let ')):
                a,b=s.replace('var ','let mut ').split('=',1)
                emit(a+'='+expr(b)+';')
            else: emit(expr(s)+';')
    return '\n'.join(out+['}']*depth)

def generate(root):
    match=(root/'vendor/math/expand.lsrk').read_text().split('// CPU')[0]
    match=match.replace('-%','-').replace('+%','+')
    utf8=(root/'vendor/data/text.lsrk').read_text()
    utf8=utf8[utf8.index('pub fn gd_utf8'):utf8.index('fn gd_digits')]
    base=(root/'vendor/base/text.lsrk').read_text()
    base=base[base.index('pub fn base_scalar'):base.index('// Case data')]
    units=[match,base,utf8]+[(root/(name+'.lsrk')).read_text().split('// Runtime only')[0] for name in ['minify','frames','effect','builders']]
    # Keep only functions reachable from a const call in the adapter.
    # In particular, frame packing, lookup and generation edits are native.
    callers=''.join(p.read_text() for p in (root/'oracle/adapter').glob('*.rs'))
    needed=set(re.findall(r'ct::(fx_\w+)\(',callers))
    functions={}
    for unit in units:
        for f in re.split(r'(?m)(?=^(?:pub )?fn )',unit):
            m=re.match(r'(?:pub )?fn (\w+)\(',f)
            if m: functions[m[1]]=f
    assert needed and needed<=functions.keys()
    pending=list(needed)
    while pending:
        for name in re.findall(r'\b(\w+)\(',functions[pending.pop()]):
            if name in functions and name not in needed:
                needed.add(name)
                pending.append(name)
    units=[f for name,f in functions.items() if name in needed]
    return '''#![allow(dead_code,unused_parens)]
macro_rules! as_u32 { ($x:expr) => { ($x as u32) } }
const fn equal_at(s:&[u8], at:u32, token:&[u8])->bool {
    let mut i=0;
    while i<token.len() {
        if s[at as usize+i]!=token[i] {return false}
        i+=1;
    }
    true
}
const fn as_u8(x:u32)->u8 {x as u8}
const fn as_u64(x:u32)->u64 {x as u64}
const fn gm_u32(x:f32)->u32 {x as u32}
const fn gm_f32(x:u32)->f32 {x as f32}
const fn gm_max(a:f32,b:f32)->f32 {a.max(b)}
const fn gm_abs(x:f32)->f32 {x.abs()}
const fn gm_ceil(x:f32)->f32 {x.ceil()}
const fn gm_round(x:f32)->f32 {x.round()}
const fn gm_finite(x:f32)->bool {x.is_finite()}
'''+'\n'.join(map(lower,units))+'\n'

if __name__=='__main__':
    print(generate(Path(__file__).resolve().parents[2]))
