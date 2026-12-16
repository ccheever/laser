"""Seed both bypasses from F4 against the real file-entry adapter."""
from .observe import bypass


def check(root,work,env,execute):
    source=(root/'secrets/src/file.rs').read_text()
    start=source.index('fn check_entry(')
    adapter=source[start:source.index('\n}',start)+2]
    call='crate::k::sec_entry(kind,directory).unwrap()'
    assert adapter.count(call)==1
    # A successful regular-file observation has Rust status 1.
    stub='if kind==1 && !directory { 1 } else { 2 }'
    controls={'original':call,'removed':stub,'ignored':'{ let _ = '+call+'; '+stub+' }'}
    src=work/'entry_controls.rs'
    code='''
use std::{fs,io,path::Path};
#[allow(dead_code,unused_imports)]
mod k { include!(env!("SECRETS_RS")); }
'''
    for case,replacement in controls.items():
        code+=adapter.replace('fn check_entry(',f'fn check_{case}(').replace(call,replacement)
        code+=f'''
#[test]
fn {case}() {{
    let path=std::env::current_exe().unwrap();
    assert!(check_{case}(&path,false).unwrap());
}}
'''
    src.write_text(code)
    binary=work/'entry_controls'
    execute('rustc','--test','--edition=2021',src,'-Lnative='+str(work),'-lstatic=sec','-o',binary,env=env)
    results={}
    for case in controls:
        trace=execute(binary,'--exact',case,'--show-output',env=env)
        assert f'test {case} ... ok' in trace
        cases={str(binary):([case],trace)}
        try:
            bypass(cases,{'sec_entry'},root,env,work)
        except AssertionError as error:
            reason=error.args[0]
            if case=='removed' and reason==('K_CALLED','unreached K adapter calls',['sec_entry']):
                results[case]='no call'
            elif case=='ignored' and reason[:3]==('survived','ALTER','sec_entry'):
                results[case]='successful result ignored'
            else:
                raise
        else:
            assert case=='original', ('bypass accepted',case)
            results[case]='both faults detected'
    return results
