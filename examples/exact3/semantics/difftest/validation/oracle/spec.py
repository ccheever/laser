from pathlib import Path
import struct
header='''from "shared.lsrk" import DtFinding
from "text.lsrk" import base_validate, base_find, base_compare, base_scalar, base_whitespace
from "radix.lsrk" import base_hex_digit'''
providers=['lead/census.lsrk','compare/compare.lsrk']

def parts(src):
    for name,file,start,end in [
        ('hex','lowering','fn hex(bytes:', '/// The plan as'),
        ('category','lowering','fn category(', '/// Run the cases;'),
        ('verdict','expansion','fn comparable(', '/// Run `cases`,')]:
        path=src/(file+'.rs')
        s=path.read_text()
        yield name,path,s[s.index(start):s.index(end,s.index(start))],Path('validation/oracle',name+'.rs').read_text()

def install(src,lib):
    for name,path,old,new in parts(src):
        path.write_text(path.read_text().replace(old,new+'\n'))
    return lib

def reference(run,work,src,dest,info):
    code=(dest/'probe.rs').read_text()
    s=(src/'expansion.rs').read_text()
    code+=s[s.index('/// How one case ended.'):s.index('/// A case, its verdict')]
    entries=[]
    for label in ('stock','adapt'):
        body=''
        for name,_,old,new in parts(src):
            if label=='stock':
                body+=old
            else:
                args={'hex':'original_bytes','category':'line','verdict':'lines,rust'}[name]
                val='(Verdict::Agree,None)' if name=='verdict' else 'String::new()'
                for f in new.split('\nfn '):
                    if not f.startswith('fn '): f='fn '+f
                    entry=f[3:f.index('(')]
                    entries.append(entry)
                    head,block=f.split('{',1)
                    body+=(head+'{'+f'if skip("{entry}"){{return {val};}}'
                        +('let original_bytes=bytes;' if name=='hex' else '')
                        +'let actual=(||{'+block.rsplit('}',1)[0]+'})();'
                        +f'if restore("{entry}"){{stock::{name}({args})}}else{{actual}}'+'}\n')
        code+='mod '+label+' {use super::*; use std::fmt::Write;\n'+body.replace('fn ','pub(super) fn ')+'}\n'
    (work/'rng.rs').write_bytes((src/'rng.rs').read_bytes())
    (work/'main.rs').write_text(code)
    run('rustc','--edition=2021','-O',work/'main.rs','-L',work,'-l','static=unit','-o',work/'ref')
    for fault in entries: run(work/'ref',fault,reject=b'assertion `left == right` failed')
    for entry in entries:
        assert run(work/'ref',entry,'substitute')==f'detected {entry}\n'.encode()
    info['rust_substitutions']=entries
    data,count=run(work/'ref').rsplit(b'COUNT ',1)
    count=int(count)
    assert count>=1000000
    (work/'vectors.txt').write_bytes(b'\n'.join(l.rstrip() for l in data.splitlines())+b'\n')
    info.update(comparisons=dict(hex=count,category=count,category_parts=count,verdict=count),bypasses=entries)

def guards(run,wasm):
    rejected=run('node','validation/oracle/guards.js',wasm).decode().splitlines()
    assert rejected==['short job','short output']
    return rejected

def replay(data,literal):
    code=[Path('validation/oracle/replay.lsrk').read_text()]
    dec=lambda s:bytes.fromhex(s[1:])
    lit=lambda s:literal(dec(s))
    for i,line in enumerate(data):
        if i%4==0:
            if i: code.append('\treturn 0')
            code.append(f'pub fn test_dt_validation_{i}() -> u32:')
        if line.startswith('L'):
            _,s,want,raw=line.split()
            call=f'dt_low_test(s: {lit(s)}, want: {lit(want)}, raw: {lit(raw)}, hex: {literal(raw[1:].encode())})'
        else:
            left,right=line.split('|')
            _,boundary,runner,*lines=left.split()
            text=b''
            ends=b''
            for s in lines:
                text+=dec(s)
                ends+=struct.pack('<I',len(text))
            note,tag,*result=right.split()
            at=left_count=0
            diag='-'
            values=b''
            if tag=='2':
                at,left_count,*parts=result
                for p in parts: values+=struct.pack('<I',len(dec(p)))+dec(p)
            elif result: diag=result[0]
            call=f'dt_exp_test(text: {literal(text)}, ends: {literal(ends)}, split: {boundary}, runner: {runner}, tag: {tag}, has: {str(note!="-").lower()}, note: {lit(note)}, diag: {lit(diag)}, at: {at}, nl: {left_count}, values: {literal(values)})'
        code.append(f'\tif not {call}: return {i+1}')
    return '\n'.join(code)+'\n\treturn 0'

faults=[('not flat or dt_compare_project','flat or dt_compare_project'),
        ('word: b"ran "):\n\t\t\tif not flat','word: b"run "):\n\t\t\tif not flat'),
        ('if err!=0','if err==0'),('if structure!=0','if structure==0'),
        ('if runner and','if not runner and'),('if i>=boundary','if i>boundary'),
        ('word: b"#types "','word: b"#typos "'),('word: b"#struct "','word: b"#struck "'),
        ('if body[i]==96','if body[i]==95'),('if c==44: comma','if c==59: comma'),
        ('tag==0x424f5448','tag==0x424f5449'),('tag==0x535452554354','tag==0x535452554355'),
        ('if colon: job[7]=1','if colon: job[7]=0'),('if comma: job[3]=1','if comma: job[3]=0'),
        ('if quoted: job[2]=1','if quoted: job[2]=0'),('job[1]-=as_u64(s.len)','job[1]-=0'),
        ('if suffix: job[2]=1','if suffix: job[2]=0'),('if c!=32 or word==0','if c!=32 and word==0'),
        ('as_u32(bytes[i])&15','as_u32(bytes[i])&14')]
faults.append(('requires bytes.len<=dst.len/2','requires bytes.len<dst.len/2'))
