"""Run the exact candidate adapter on each fault and require all bindings."""
from pathlib import Path


def probe(run,build):
    candidate=Path("oracle/candidate.rs").read_text()
    reference=(build/"reference.rs").read_text()
    pre=reference[:reference.index("impl ReplayLaunch")]
    adapter=Path("oracle/adapter/replay.rs").read_text()
    src='extern crate self as ses_bindings;\ninclude!("probe_bindings.rs");\n'+candidate.replace('include!("reference.rs");',pre+adapter)
    (build/"probe.rs").write_text(src)
    bindings=(build/"hosting.rs").read_text()
    rejected=[]
    for name in ["", "ses_host_candidate","ses_host_launch_complete","ses_host_candidate_text","ses_hosting_path"]:
        code=bindings
        if name:
            i=bindings.index("{",bindings.index("pub fn "+name+"("))+1
            code=bindings[:i]+"return Err(LaserError::ContractViolation);"+bindings[i:]
        (build/"probe_bindings.rs").write_text(code)
        run("rustc","--edition=2021","-Awarnings","probe.rs","-L.","-lstatic=hosting")
        out=run("./probe",fail=bool(name))
        if not name:
            assert out==Path("oracle/candidate.tsv").read_text()
        else:
            rejected.append(name)
    return rejected
