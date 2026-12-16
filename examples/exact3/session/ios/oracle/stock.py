"""Exercise the navigation fixture before installing any adapter."""
from workspace import crate,tree,workspace,work,config

def navigation(run,report):
    original=tree/"session/ios"
    assert not (crate/"build.rs").exists()
    for p in original.rglob("*.rs"):
        assert (crate/p.relative_to(original)).read_bytes()==p.read_bytes()
    name="a_refused_publication_or_fixture_leaves_both_journeys_observable"
    p=run("cargo","test",*config,"-p","exact-session-ios","--test","navigation_forms",
          "--","--exact",name,cwd=workspace,fail=False)
    (work/"stock-navigation.log").write_text(p.stdout+p.stderr)
    report["stock_navigation"]={"exit":p.returncode,"stdout":p.stdout.replace(str(work),"$WORK")}
    if "test result:" not in p.stdout:
        report["stock_navigation"]["stderr"]=p.stderr.replace(str(work),"$WORK")[-2000:]
    return p.returncode==0 and "1 passed" in p.stdout
