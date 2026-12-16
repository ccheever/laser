"""Compile real consumers under independent proc-macro codegen settings."""
from adapter.probe import consumer,compile_macro,work,ref,root,sp
from adapter.overlay import here
import re,shutil

def observe(args,case):
    exe=work/case
    p=sp.run([*args,here/(case+".rs"),"-o",exe],text=True,capture_output=True)
    if p.returncode:
        reason=re.search(r"help: message: (.+)",p.stderr)
        assert reason and "proc-macro derive panicked" in p.stderr,p.stderr
        return reason[1]
    return sp.check_output([exe],text=True).strip()

def boundaries():
    lib=work/"libgdr.rlib"
    cases=[]
    for debug in ("no","yes"):
        for checked in ("no","yes"):
            flags=["-Cdebug-assertions="+debug,"-Coverflow-checks="+checked]
            results=[]
            for src,name in [(root,"stock"),(ref,"adapted")]:
                macro=compile_macro(src/"game/derive/src",name,lib,flags)
                args=consumer(macro,lib)
                results.append({k:observe(args,k) for k in (["custom","shadows","tag","tag_enum"] if not cases else ["tag","tag_enum"])})
            print(flags,results,flush=True)
            cases.append(dict(debug=debug,checked=checked,stock=results[0],adapted=results[1]))
    for case in cases:
        assert case["stock"]==case["adapted"],case
        assert case["stock"]["tag"]==("attempt to add with overflow" if case["checked"]=="yes" else "[1, 2]")
    assert cases[0]["stock"]["custom"]=="Picture(7)"
    # Force the same transport paths used for fields above the u32 limit.
    macro=compile_macro(ref/"game/derive/src","fragmented",lib,["--cfg","gdr_fragment_test"])
    args=consumer(macro,lib)
    for k in ("custom","shadows"):
        assert observe(args,k)==cases[0]["stock"][k]
    from adapter.probe import records,declarations
    return dict(profiles=cases,fragmented_records=records(args),fragmented_declarations=declarations(args))

def large():
    from adapter.probe import rust
    src=ref/"game/derive/src"
    for name in ("list.rs","pieces.rs"):
        shutil.copy(src/name,work/name)
    shutil.copy(root/"game/derive/src/list.rs",work/"stock_list.rs")
    shutil.copy(here/"large.rs",work/"large.rs")
    sp.run(rust()+["-Awarnings","--extern",f"gdr={work}/libgdr.rlib",work/"large.rs","-o",work/"large"],check=True)
    result=sp.check_output([work/"large"],text=True)
    print("components",result.strip(),flush=True)
    return dict(zip(("paths","unique","expansion_bytes","stock_us","integrated_us"),map(int,result.split())))
if __name__=="__main__": boundaries()
