"""Measure both compiler overflow policies, independently of debug assertions."""
from pathlib import Path


def check(rust,tree,d,run):
    code = ['#![allow(dead_code)]\nmod k {include!("web.rs");}']
    for name,root in [("reference",rust),("subject",tree)]:
        src=(root/"store/web/src/format.rs").read_text()
        body=src[src.index("thread_local! {"):src.index("fn scalar_span")].rsplit("#[cfg",1)[0]
        if name=="subject":
            body="use crate::k;\n"+body+src[src.index("pub(crate) fn publish_meter"):src.index("fn word_loan")]
        code.append("mod "+name+" {\n"+body+"""
            pub fn probe(before:usize,n:usize)->(Option<u64>,usize) {
                READ_BYTES.set([before,0,0]);
                let result = std::panic::catch_unwind(|| work(0,n)).ok();
                (result,READ_BYTES.get()[0])
            }
        }""")
    src=d/"overflow.rs"
    src.write_text("\n".join(code)+"\n"+Path("oracle/overflow.rs").read_text())
    rows=[]
    for checked,debug in (("yes","no"),("no","yes")):
        out=d/("overflow-"+checked)
        run("rung3","rustc","--edition=2021",src,"--cfg",'feature="observe"',
            "-C","overflow-checks="+checked,"-C","debug-assertions="+debug,
            "-Lnative="+str(d),"-lstatic=web","-o",out)
        n=int(run("rung3",out,checked))
        assert n>0
        rows.append(dict(overflow_checks=checked,debug_assertions=debug,passed=n))
    print("Meter overflow",rows,flush=True)
    return rows
