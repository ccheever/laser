"""Add private probes beside the original source in a disposable copy."""
from pathlib import Path
import os
from contextlib import contextmanager


@contextmanager
def with_probes(tree,dest):
    source = tree/"session/src/hosts"
    files = {}
    env = os.environ.copy()
    try:
        for key in ["style","undo"]:
            path=source/(key+".rs")
            files[path]=path.read_bytes()
            fixture=(source/(key+"_tests.rs")).read_text()
            extra=Path("oracle",key+"_probe.rs").read_text()
            if key=="undo":
                assert fixture.count("use exact_session_web::Web;")==1
                fixture=fixture.replace("use exact_session_web::Web;","use self::Probe as Web;")
                head=Path("oracle/head.rs").read_text()
                if b"link: k::SesHostLink" in files[path]:
                    # The probe constructs literal fixtures. Copy the same
                    # input metadata into the linked representation.
                    mirror=b"undid: Option<usize>" in files[path]
                    def project(undid,arg):
                        fields=f"undid: {undid}, argument: {arg},"
                        return (fields if mirror else "")+(
                            f"link:k::SesHostLink{{inverse:({undid}).map_or(0,|x:usize|x as u64+1),argument:u32::from({arg})}},")
                    head=head.replace("undid: None,\n                argument: i % 4 == 0,",project("None","i % 4 == 0"))
                    expr="if i % 6 >= 4 { held.edits.last().unwrap().head } else { None }"
                    head=head.replace("undid: "+expr+",\n                argument: false,",project(expr,"false"))
                    head=head.replace("if saved.argument","if saved.link.argument!=0")
                    head=head.replace("=> s.undid,", "=> s.link.inverse.checked_sub(1).map(|i|i as usize),")
                extra+=head
            with path.open("a") as f:
                f.write("\n#[cfg(test)] mod measured {\n"+fixture+"\n"+extra+"\n}\n")
            env[f"SES_{key.upper()}_OUT"]=str(dest/(key+".json"))
        yield env
    finally:
        for path,data in files.items():
            path.write_bytes(data)


def measure(tree,dest,run):
    with with_probes(tree,dest) as env:
        from relink import link
        binary=link(tree,dest,run,env)
        if binary:
            output=run(binary,"measure_host_","--nocapture","--test-threads=1",cwd=tree/"session",env=env)
        else:
            output=run("cargo","test","--offline","--locked","-p","exact-session","--lib",
                       "--","measure_host_","--nocapture","--test-threads=1",cwd=tree,env=env)
        assert "2 passed; 0 failed" in output,output[-1000:]
        args=["hosts::undo::measured::","--ignored","--test-threads=1"]
        cmd=[binary] if binary else ["cargo","test","--offline","--locked","-p","exact-session","--lib","--"]
        listing=run(*cmd,*args,"--list",cwd=tree/"session",env=env)
        expected={line.split(": ")[0] for line in listing.splitlines() if line.endswith(": test")}
        cases=run(*cmd,*args,cwd=tree/"session",env=env)
        assert expected and "0 failed;" in cases,cases[-1000:]
        for line in Path("oracle/lookup.txt").read_text().splitlines():
            assert line+"\n" in output,line
        passed=[s.split()[1] for s in cases.splitlines() if s.startswith("test ") and s.endswith(" ... ok")]
        assert set(passed)==expected,(passed,expected)
        return sorted(passed)
