from pathlib import Path
from rustlib import libraries

def fragments(src):
    for unit,start,end in [('observe','pub fn number(', '/// Error reported by'),
                           ('oracle','fn hash(', '/// Numbers a source answers')]:
        file=src/(unit+'.rs')
        s=file.read_text()
        yield file,s[s.index(start):s.index(end)],Path('driver/oracle','observe.rs' if unit=='observe' else 'hash.rs').read_text()

def install(src,lib):
    for file,before,after in fragments(src):
        file.write_text(file.read_text().replace(before,after+'\n'))
    return lib

def reference(run,work,src,dest,info):
    code='''#![allow(unused_imports, dead_code)]
use exact_plan::Value;
mod binding {include!("abi/unit.rs");}
use binding::ffi as dt_ffi;
mod rng;
mod stock {
    use exact_plan::Value;
'''
    adapters=''
    for file,before,after in fragments(src):
        code+=before.replace('fn hash(', 'pub(super) fn hash(')
        adapters+=after
    import substitute
    replacements={
        'value':'stock::value(v)',
        'quote':'stock::quote(s)',
        'number':'stock::number(n)',
        'hash':'stock::hash(seed,text)',
    }
    entries=list(replacements)
    for name in entries:
        start=adapters.index('{',adapters.index('fn '+name+'('))+1
        adapters=adapters[:start]+'if bypass("'+name+'"){return Default::default();}'+adapters[start:]
    (work/'rng.rs').write_bytes((src/'rng.rs').read_bytes())
    (work/'main.rs').write_text(substitute.instrument(code+'}\n'+adapters+(dest/'probe.rs').read_text(),replacements))
    flags=libraries(run,src,'exact-plan')
    (work/'args').write_text('\n'.join(flags)+'\n')
    run('rustc','--edition=2021','-Cpanic=abort','-O',work/'main.rs','-L',work,'-l','static=unit','@'+str(work/'args'),'-o',work/'ref')
    for fault in entries:
        run(work/'ref',fault,reject=b'assertion `left == right` failed')
    substitute.check(run,work,entries,info)
    data,count=run(work/'ref').rsplit(b'COUNT ',1)
    count=int(count)
    assert count>=1000000
    (work/'vectors.txt').write_bytes(data)
    info.update(comparisons=dict(value=count,quote=count,number=count,hash=2*count),bypasses=entries)

def replay(data,literal):
    out=[Path('driver/oracle/guards.lsrk').read_text()]
    for i,line in enumerate(data):
        tape,expected,seed,h=line.split()
        t=literal(bytes.fromhex(tape))
        e=literal(bytes.fromhex(expected))
        out.append(f'''pub fn test_dt_print_{i}() -> u32:
	return dt_driver_compare(tape: {t}, want: {e}, seed: {seed}, hash: {h})''')
    return '\n'.join(out)

faults=[('bits&0x7fffffffffffffff','bits&0xffffffffffffffff'),
        ('>0x7ff0000000000000','>=0x7ff0000000000000'),('c<32','c<=32'),
        ('x=110','x=114'),('as_u32(frame)>1','as_u32(frame)>2'),
        ('tag>8','tag>=8'),('at!=tape.len','at==tape.len'),
        ('n>tape.len-at','n>=tape.len-at'),('depth>=frames.len','depth>frames.len'),
        ('if base_validate(s)!=','if base_validate(s)=='),('0x100000001b3','0x100000001b4'),
        ('0xcbf29ce484222325','0xcbf29ce484222324')]
