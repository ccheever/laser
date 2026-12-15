"""Preserve the original declarations and inline test path. Replace all scalar methods."""
from pathlib import Path

faults=dict(access="false",disk="[0.;2]",relative="V::ZERO",rel_vel="V::ZERO",effective="0.",
            capture_point="false",bounce_point="false",width="0",bears_load="false",
            support_gap="0.",prepare="()",refresh="()",relax_refresh="()",
            capture="()",warm="()",solve_inner="0",bounce="()",resist="()")

def install(src,skip=False):
    path=src/"solver/row.rs"
    text=path.read_text()
    declarations=[]
    for name in ("BodyVel","BodyPose","Point","RowPoints","Row","Roll"):
        i=text.index("pub(crate) struct "+name+" {")
        declarations.append(text[text.rindex("#[derive",0,i):text.index("\n}",i)+2])
    tests=text[text.index('#[cfg(test)]\n#[path = "../../tests/unit/held.rs"]'):].split("mod held_tests;")[0]+"mod held_tests;"
    adapter=Path(__file__).with_name("adapter").joinpath("row.rs").read_text()
    if skip:
        for label,value in faults.items():
            i=adapter.index("{",adapter.index("fn "+label+"("))+1
            seed='if std::env::var("P3_FAULT").as_deref()==Ok("'+label+'"){return '+value+';}'
            adapter=adapter[:i]+seed+adapter[i:]
    path.write_text("\n".join(["use super::*;",*declarations,adapter,tests,""]))

suites=[
    ("unit","3d",["--lib","--","--include-ignored","--test-threads=1",
                   "solver::row::held_tests::","solver::relaxation_tests::","support_tests::"]),
    ("integration","3d",["--test","constraints","--test","stacks","--","--include-ignored","--test-threads=1"]),
    ("hulls","hulls",["--","--test-threads=1"])]
suites.append(("stock-unit",*suites[0][1:]))
