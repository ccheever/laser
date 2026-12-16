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


def all_entries(root,work,env,required,execute):
    """Compile separate consuming, absent and Rust-returning callers for every ABI entry."""
    from pathlib import Path
    table=Path(__file__).with_name("projections.tsv")
    fixtures=[line.split("\t") for line in table.read_text().splitlines()[1:]]
    assert {name for name,_,_ in fixtures}==required and len(fixtures)==len(required)
    code='''
#![allow(dead_code,unused_imports,unused_variables,unused_mut)]
mod k { include!(env!("SECRETS_RS")); }
mod records { include!(env!("RECORDS_RS")); }
mod trail { include!(env!("TRAIL_RS")); }
mod held { include!(env!("HELD_RS")); }
'''
    for name,args,reference in fixtures:
        setup="let mut dst=[0u8;512];"
        scope="k::"
        if name.startswith("r#"):
            scope="session."
            owner="records" if name in ("r#read","r#write","r#count") else "trail"
            if name in ("r#retain","r#pending_action","r#held_marker"): owner="held"
            setup+="let mut session="+owner+"::host::Session::new(1).unwrap();session.create(0).unwrap();"
            if name=="r#held_marker":
                setup+='session.retain(0,b"a",b"/b").unwrap();'
            if name=="r#read":
                setup+='session.write(0,b"k",b"v",true,false).unwrap();'
        call=f"{scope}{name}({args}).unwrap()"
        for variant,result in [("consume",call),("remove",reference),("ignore","{let _="+call+"; "+reference+"}")]:
            case=variant+"_"+name.replace("r#","")
            code+=f"#[test] fn {case}() {{ {setup} let observed={result}; assert_eq!(observed,{reference}); }}\n"
    src=work/"projection_controls.rs"
    src.write_text(code)
    binary=work/"projection_controls"
    execute("rustc","--test","--edition=2021",src,"-Lnative="+str(work),"-lstatic=sec","-lstatic=records","-lstatic=trail","-lstatic=held","-o",binary,env=env)
    trace=execute(binary,"--test-threads=1","--show-output",env=env)
    responses={}
    import re
    sections=re.split(r'^---- (.+?) stdout ----$',trace,flags=re.M)
    output=dict(zip(sections[1::2],sections[2::2]))
    for name,_,_ in fixtures:
        for variant in ("consume","remove","ignore"):
            case=variant+"_"+name.replace("r#","")
            assert f"test {case} ... ok" in trace
            lines=f"---- {case} stdout ----\n"+output.get(case,"")
            cases={str(binary):([case],lines)}
            try:
                bypass(cases,{name},root,env,work)
            except AssertionError as error:
                reason=error.args[0]
                if variant=="remove":
                    assert reason==("K_CALLED","unreached K adapter calls",[name]),reason
                elif variant=="ignore":
                    assert reason[:3]==("survived","ALTER",name),reason
                else:
                    raise
            else:
                assert variant=="consume", ("accepted fallback",case)
        responses[name]=["missing call","ignored answer"]
    return dict(entries=len(required),removed_refused=len(responses),fallback_refused=len(responses),witnesses=responses)
