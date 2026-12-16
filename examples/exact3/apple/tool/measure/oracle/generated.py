"""Seeded differentials over the native ABI, including private reference readers."""
from pathlib import Path
import json,shutil,subprocess,os
def generate(work,tree,flags,count,selected="all"):
    src=tree/"apple/tool/src"
    text=(src/"launch.rs").read_text()
    (work/"lines_of.rs").write_text(text[text.index("fn lines_of("):text.index("/// Launches the two installed")])
    shutil.copy("oracle/launch_compare.rs",work)
    private=work/"apple/tool/src/ratchets.rs"
    source=private.read_text().split("fn wire_output(")[0]
    source=source.replace('mod sample;','pub mod sample;')
    private.write_text(source+"\n"+Path("oracle/ratchet_compare.rs").read_text())
    rows=work/"apple/tool/src/rows.rs"
    rows.write_text(rows.read_text().split("pub fn compare(n:usize)")[0]+"\n"+Path("oracle/revision_compare.rs").read_text())
    (work/"differential.rs").write_text("""
mod k { include!("abi/measure.rs"); }
use exact_apple_tool::{root,ledger,build,failure,Failure,Result};
#[path="apple/tool/src/ratchets.rs"] mod sizing;
mod launch_compare;
fn main(){
    let n=std::env::args().nth(1).unwrap().parse().unwrap();
    launch_compare::fixed();
    launch_compare::boundaries();
    launch_compare::run(n);
    sizing::differential(n);
    sizing::sample::compare(n);
}
""")
    cmd=["rustc","--edition=2021","--cap-lints=allow","-O","differential.rs",*flags,"-Lnative=.","-lstatic=measure","-o","differential"]
    subprocess.run(cmd,cwd=work,check=True)
    from collections import deque
    import threading
    with subprocess.Popen(["./differential",str(count)],cwd=work,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True) as p:
        lines=deque(maxlen=36)
        reader=threading.Thread(target=lines.extend,args=(p.stderr,))
        reader.start()
        answers={}
        for line in p.stdout:
            print(line,end="",flush=True)
            label,number=line.split()
            answers[label]=int(number)
        reader.join()
        if p.wait():raise RuntimeError("".join(lines))
    assert answers["launch"]==count and answers["float_edges"]>0
    from gen_assess import tests
    assert tests(work/"assess-fixed.jsonl")==Path("oracle/assess_tests.lsrk").read_text()
    assert all(answers[name]==count for name in ("assess","limits","config","interim","scope","lines"))
    import gen_revision
    assert gen_revision.tests(work/"revision-fixed.jsonl")==Path("oracle/revision_tests.lsrk").read_text()
    assert answers["add"]==answers["revise"]==count
    code=(src/"ratchets/recording.rs").read_text()
    (work/"round.rs").write_text(code[code.index("fn round("):code.index("/// Preserve")])
    shutil.copy("oracle/overflow.rs",work)
    for checked,debug in [("yes","no"),("no","yes")]:
        subprocess.run(["rustc","--edition=2021","-O","-C","overflow-checks="+checked,"-C","debug-assertions="+debug,
                        "overflow.rs","-Lnative=.","-lstatic=measure","-o","overflow"],cwd=work,check=True)
        total,enabled=subprocess.check_output(["./overflow"],text=True,cwd=work).split()
        assert (enabled=="true")==(checked=="yes")
        answers["overflow_"+checked]=int(total)
    return answers
