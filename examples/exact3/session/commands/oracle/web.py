"""Additional consumers of support/interfaces.rs and walk-fixtures.rs."""
import hashlib, json, os, re, subprocess, sys
from pathlib import Path
from shlex import join


def check(tree,target,side):
    assert ("ses_commands" in (tree/"session/Cargo.toml").read_text())==(side=="linked")
    cmd=["cargo","test","--offline","--locked","-p","exact-session-web","--test","cli",
         "--","--test-threads=1","four_rows_web","notes_cli_web"]
    env=dict(os.environ,CARGO_NET_OFFLINE="true",CARGO_PROFILE_DEV_DEBUG="0",TMPDIR=str(target.parent/"ct"))
    env.pop("RUST_TEST_THREADS",None)
    env.pop("EXACT_VERIFY_TEST_BINARY",None)
    print(side,join(cmd),flush=True)
    p=subprocess.run(cmd,cwd=tree,env=env,capture_output=True,text=True)
    log=p.stdout+p.stderr
    (target/(side+"-web.log")).write_text(log)
    cases=dict(re.findall(r"^test (\w+) \.\.\. (ok|FAILED)$",p.stdout,re.M))
    print(cases,flush=True)
    # stdout also contains whole schemas and page dumps for failed cases.
    failures=re.findall(r"^thread .*?panicked at .*?(?=\nnote:|\n\n|\Z)",p.stdout,re.S|re.M)
    report=dict(command=join(cmd),cases=cases,exit=p.returncode,
                test_sha256=hashlib.sha256((tree/"session/web/tests/cli.rs").read_bytes()).hexdigest(),
                failures=[x.replace(str(tree),"$ORACLE").replace(str(target),"$TARGET") for x in failures])
    if not cases: print(log[-2000:])
    assert len(cases)==3 and p.returncode==(101 if "FAILED" in cases.values() else 0)
    return report


def record(target,side):
    assert side in ("stock","linked")
    path=Path("web.json")
    data={} if side=="stock" else json.loads(path.read_text())
    data[side]=check(target/"commands_workspace",target,side)
    path.write_text(json.dumps(data,indent=2)+"\n")
    for key in ("cases","exit","test_sha256"):
        assert data[side][key]==data["stock"][key]


if __name__=="__main__":
    record(Path(os.environ["CARGO_TARGET_DIR"]).resolve(),sys.argv[1])
