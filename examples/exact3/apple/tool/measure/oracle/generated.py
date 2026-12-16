"""Seeded differentials over the native ABI, including private reference readers."""
from pathlib import Path
import json,shutil,subprocess,os
def generate(work,tree,flags,count,selected="all"):
    src=tree/"apple/tool/src"
    text=(src/"launch.rs").read_text()
    (work/"lines_of.rs").write_text(text[text.index("fn lines_of("):text.index("/// Launches the two installed")])
    shutil.copy("oracle/launch_compare.rs",work)
    (work/"differential.rs").write_text("""
mod k { include!("abi/measure.rs"); }
mod launch_compare;
fn main(){
    let n=std::env::args().nth(1).unwrap().parse().unwrap();
    launch_compare::fixed();
    launch_compare::boundaries();
    launch_compare::run(n);
}
""")
    cmd=["rustc","--edition=2021","--cap-lints=allow","-O","differential.rs",*flags,"-Lnative=.","-lstatic=measure","-o","differential"]
    subprocess.run(cmd,cwd=work,check=True)
    p=subprocess.run(["./differential",str(count)],cwd=work,stdout=subprocess.PIPE,text=True,check=True)
    print(p.stdout,flush=True)
    answers={line.split()[0]:int(line.split()[1]) for line in p.stdout.splitlines()}
    assert answers["launch"]==count and answers["float_edges"]>0
    return answers
