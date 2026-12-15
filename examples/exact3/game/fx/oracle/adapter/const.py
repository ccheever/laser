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
        s=s.replace('edit ','')
        s=s.replace(' and ',' && ').replace(' or ',' || ').replace('not ','!')
        s=re.sub(r'\b(?:edit )?(\w+): (?=[^,)])','',s)
        s=re.sub(r'\b(\w+):(?=[,)])',r'\1',s)
        s=re.sub(r'(\w+)\.len\b',r'(\1.len() as u32)',s)
        s=re.sub(r'(\w+)\.take\((\w+)\)',r'\1.split_at(\2 as usize).0',s)
        s=re.sub(r'(\w+)\[([^\]]+)\]',r'\1[(\2) as usize]',s)
        return s.replace('f32_to_bits(', 'f32::to_bits(').replace('f32_from_bits(', 'f32::from_bits(')
    for line in body.splitlines():
        s=line.strip()
        if not s or s.startswith(('//','@')): continue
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
        elif s.startswith(('if ','else:')):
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
    units=[match,utf8]+[(root/(name+'.lsrk')).read_text().split('// Runtime only')[0] for name in ['minify','frames','effect','builders']]
    # Const declarations only validate spans. Region payloads and the
    # regions-present query are handled exclusively by the native ABI.
    frames=units[3]
    units[3]=frames[:frames.index('pub fn fx_region(')]+frames[frames.index('pub fn fx_run_valid('):]
    # Emit and Trail declarations are exclusively runtime ABI callers.
    units[-1]=units[-1][:units[-1].index('pub fn fx_emit')]+units[-1][units[-1].index('pub fn fx_style_edit'):]
    return '''#![allow(dead_code,unused_parens)]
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
