"""Compile the original and linked lookup under independent rustc check flags."""
from pathlib import Path
import json
import os
import subprocess
import sys
from adapter.install import undo


def lookup(text,linked):
    source=text[text.index("pub(super) struct AcceptedEdit"):text.index("impl SavedSplice")]
    i=text.index("pub(super) fn argument_splice")
    source+=text[i:text.index("\n}",i)+2]+"\n"
    if linked:
        source=source.replace("use style::{Offer,OfferEvents,message};","")
    fields=("link:k::ses_host_saved_link(0,true).unwrap()" if linked else "undid:None,argument:true")
    return source+Path("oracle/overflow.rs").read_text().replace("LINK_FIELDS",fields)


def check(lib):
    lib=lib.resolve()
    work=lib.parent/"host_overflow"
    work.mkdir(exist_ok=True)
    src=(Path(os.environ["RUST_TREE"])/"session/src/hosts/undo.rs").read_text()
    code="#![allow(dead_code)]\n"
    for name,text in (("stock",src),("linked",undo(src))):
        code+="mod "+name+" { pub(super) struct SourceSplice { file:String }\n"+lookup(text,name=="linked")+"}\n"
    code+="fn main() { std::panic::set_hook(Box::new(|_| {})); let original=stock::trial(); assert_eq!(original,linked::trial()); println!(\"{original:?}\"); }\n"
    (work/"probe.rs").write_text(code)
    subprocess.run(["rustc","--edition=2021","--crate-type=rlib","--crate-name=ses_bindings",
                    lib/"session.rs","-o","libses_bindings.rlib"],cwd=work,check=True)
    results=[]
    for overflow in ("yes","no"):
        for debug in ("yes","no"):
            flags=["-C","overflow-checks="+overflow,"-C","debug-assertions="+debug]
            subprocess.run(["rustc","--edition=2021","-O",*flags,"--extern","ses_bindings=libses_bindings.rlib",
                            "-L",lib,"-lstatic=session","probe.rs"],cwd=work,check=True)
            result=subprocess.check_output([work/"probe"],text=True).strip()
            assert json.loads(result)==[0,-1 if overflow=="yes" else 1,1,0],result
            results.append(dict(flags=flags,matched=result))
    print("Index boundary comparisons",results,flush=True)
    Path("oracle/overflow.json").write_text(json.dumps(dict(compiler=os.environ["K_PIN"],
        rust=os.environ["EXACT3_PIN"],runs=results),indent=2)+"\n")


if __name__=="__main__":
    check(Path(os.environ["CARGO_TARGET_DIR"])/sys.argv[1])
