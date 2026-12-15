"""Keep original tests, signatures, cfgs and host types in a disposable mirror."""
from pathlib import Path

def replace(s, before, after, count=1):
    assert s.count(before)==count,(before,s.count(before))
    return s.replace(before,after)

def body(s, name, text):
    at=s.index('fn '+name+'(')
    brace=s.index('{',at)
    indent=s[s.rfind('\n',0,at)+1:at]
    indent=indent[:len(indent)-len(indent.lstrip())]
    end=s.index('\n'+indent+'}',brace)
    return s[:brace+1]+'\n'+text+s[end:]

def install(out,work):
    src=out/'src'
    lib=src/'lib.rs'
    with lib.open('a') as f:
        f.write(f'\n#[path="{work}/abi/ao.rs"] mod k;\n')
    path=src/'clock.rs'
    s=path.read_text()
    for name in ('bracket_wall','boot_clock'):
        i=s.index('fn '+name+'(')
        s=s[:i]+s[s.index('\n}',i)+2:]
    s=replace(s,'epoch.as_secs_f64() * 1_000. - elapsed','ao_wall(epoch.as_secs_f64(), elapsed).unwrap()')
    s=replace(s,'let seconds = libc','if !ao_local(epoch).unwrap() { return Err(unavailable()); }\n    let seconds = libc')
    s=replace(s,'local.assume_init().tm_gmtoff as f64 / 60.','ao_zone(local.assume_init().tm_gmtoff as i64).unwrap()')
    s=replace(s,'if engine.is_open() {','if ao_open(1,engine.is_open(),false).unwrap()==0 {',2)
    s=replace(s,'if launch.time.is_none() {','if ao_open(1,false,launch.time.is_some()).unwrap() & 1 != 0 {',2)
    s=replace(s,'live + elapsed()','ao_live(live,elapsed()).unwrap()')
    s=replace(s,'offset + at','ao_live(offset,at).unwrap()')
    s=replace(s,'launch.clock.unwrap_or(0.) + elapsed','ao_live(launch.clock.unwrap_or(0.),elapsed).unwrap()')
    path.write_text(s+'\nuse crate::k::*;\n'+Path('oracle/adapter/clock.rs').read_text())
