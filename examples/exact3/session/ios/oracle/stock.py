"""Reproduce the failing navigation fixture with all K patches removed."""
from workspace import crate,tree,workspace,work,config
import shutil

def navigation(run,report):
    original=tree/"session/ios"
    paths=[crate/"build.rs"]+[crate/"src"/(name+".rs") for name in
           ("carrier","design","edit","lib","main","pool","replay")]
    saved={p:p.read_bytes() for p in paths}
    try:
        paths[0].unlink()
        for p in paths[1:]:
            shutil.copy2(original/p.relative_to(crate),p)
        for p in original.rglob("*.rs"):
            assert (crate/p.relative_to(original)).read_bytes()==p.read_bytes()
        name="a_refused_publication_or_fixture_leaves_both_journeys_observable"
        p=run("cargo","test",*config,"-p","exact-session-ios","--test","navigation_forms",
              "--","--exact",name,cwd=workspace,fail=False)
        (work/"stock-navigation.log").write_text(p.stdout+p.stderr)
        report["stock_navigation"]={"exit":p.returncode,"stdout":p.stdout.replace(str(work),"$WORK")}
        if "test result:" not in p.stdout:
            report["stock_navigation"]["stderr"]=p.stderr.replace(str(work),"$WORK")[-2000:]
    finally:
        for path,data in saved.items():
            path.write_bytes(data)
