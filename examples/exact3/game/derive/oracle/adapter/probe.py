"""Run the actual macro over a stock consumer without rebuilding its dependencies."""
import os,sys,json,subprocess as sp
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from native import work
from adapter.overlay import ref,overlay,bridge,root
from generated import generate
from adapter.mode import mode_flags

def rust():
    return json.loads((work/"rustc.json").read_text())
def compile_macro(src, name, lib, flags=()):
    ext="dylib" if sys.platform=="darwin" else "so"
    target=work/f"lib{name}.{ext}"
    args=rust()+["--extern","proc_macro","--extern",f"gdr={lib}","--crate-name",name,
                 "--crate-type","proc-macro","-Copt-level=0",*flags,*mode_flags(flags),src/"lib.rs","-o",target]
    sp.run(args,check=True)
    return target
def consumer(lib,bridge_lib):
    return rust()+["-Copt-level=0","--extern",f"gd_macro={lib}","--extern",f"gdr={bridge_lib}"]
def runfile(args,src,label):
    file=work/f"{label}.rs"
    file.write_text(src)
    sp.run(args+[file,"-o",work/label],check=True)
    return sp.check_output([work/label],text=True)
def records(args):
    def adapt(src):
        return src.replace(",Data)]",",gd_macro::Data)]").replace(", Data)]",", gd_macro::Data)]")
    (work/"adapted.rs").write_text(adapt(generate()[1]))
    src=adapt(Path("oracle/records.rs").read_text()).replace('/generated.rs','/adapted.rs')
    data=runfile(args,src,"adapted_records")
    assert [l.rstrip() for l in data.splitlines()]==Path("oracle/records.txt").read_text().splitlines()
    return len(data.splitlines())
def declarations(args):
    src=Path("oracle/declarations.rs").read_text().replace("use exact_game_derive::components;","use gd_macro::{components,assets};").replace("{assets,Picture","{Picture").replace("{Data,Track","{Track").replace(", Data)]",", gd_macro::Data)]").replace(",Data)]",",gd_macro::Data)]")
    data=runfile(args+["--crate-name","declarations"],src,"adapted_declarations")
    assert data==Path("oracle/declarations.txt").read_text(),data
    return len(data.splitlines())
def flags(cmd):
    outputs=[]
    for debug in ("yes","no"):
        for enabled in ([],["--cfg","exact_game_development"]):
            out=work/"flags"
            sp.run(cmd+["oracle/adapter/flags.rs","-Cdebug-assertions="+debug,*enabled,"-o",out],check=True)
            outputs.append(sp.check_output([out],text=True).strip())
    return outputs

def probe():
    lib=work/"libgdr.rlib"
    macro=compile_macro(ref/"game/derive/src","gd_macro",lib)
    args=consumer(macro,lib)
    from builds import harvest
    stock=rust()
    replace=next(i for i,k in enumerate(stock) if k.startswith("exact_game_derive="))
    stock[replace]="exact_game_derive="+str(macro)
    built=harvest(stock+["--extern",f"gdr={lib}"])
    assert built==Path("oracle/builds.txt").read_text(),built
    cases=flags(rust())
    assert cases==flags(stock+["--extern",f"gdr={lib}"]) and len(set(cases))==2,cases
    return {"development_flags":len(cases),"builds":len(built.splitlines()),"records":records(args),"declarations":declarations(args)}
if __name__=="__main__":
    os.environ["CARGO_PKG_NAME"]="gdr-oracle"
    if "build" in sys.argv: bridge()
    overlay()
    print(probe())
