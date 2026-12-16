"""Compile real consumers under independent proc-macro codegen settings."""
from adapter.probe import consumer,compile_macro,work,ref,root,sp
from adapter.overlay import here
import re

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
                results.append({k:observe(args,k) for k in (["custom","tag"] if not cases else ["tag"])})
            print(flags,results,flush=True)
            cases.append(dict(debug=debug,checked=checked,stock=results[0],adapted=results[1]))
    for case in cases:
        assert case["stock"]==case["adapted"],case
        assert case["stock"]["tag"]==("attempt to add with overflow" if case["checked"]=="yes" else "[1, 2]")
    assert cases[0]["stock"]["custom"]=="Picture(7)"
    return cases
if __name__=="__main__": boundaries()
