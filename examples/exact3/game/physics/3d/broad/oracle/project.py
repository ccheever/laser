from pathlib import Path
faults=("remove","update","query","overlapping")
def install(src,skip=False):
    tree=src/"tree.rs"
    s=tree.read_text()
    tests=s[s.index('#[cfg(test)]\n#[path = "../tests/unit/overlaps.rs"]'):]
    code=Path(__file__).with_name("adapter").joinpath("tree.rs").read_text()
    if skip:
        for name in faults:
            at=code.index("{",code.index("pub fn "+name+"("))+1
            code=code[:at]+'if std::env::var("P3_FAULT").as_deref()==Ok("'+name+'"){return;}'+code[at:]
    tree.write_text(code+"\n"+tests)
suites=[
    ("tree","3d",["--lib","--","--include-ignored","--test-threads=1","tree::overlap_tests"]),
    ("refresh","3d",["--lib","--","--include-ignored","--test-threads=1","fallback_tests::","expand_tests::","restore_tests::","broadphase::"]),
    ("topology","3d",["--test","topology","--","--include-ignored","--test-threads=1"]),
    ("hulls","hulls",["--","--test-threads=1"])]
