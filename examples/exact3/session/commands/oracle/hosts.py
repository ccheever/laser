"""Run named-host hourly proxy cases with their own prebuilt CLI."""
from pathlib import Path
import json, os, re, subprocess, tempfile


def binary(tree,env):
    cmd=["cargo","test","--offline","--locked","-p","exact-session",
         "--test","hosts_cli","--no-run","--message-format=json"]
    data=subprocess.check_output(cmd,cwd=tree,env=env,text=True)
    tests=[o["executable"] for o in map(json.loads,data.splitlines())
           if o.get("executable") and o["target"]["name"]=="hosts_cli"]
    assert len(tests)==1
    return Path(tests[0])


def hourly(tree,target,test,cli):
    env=dict(os.environ,EXACT_SESSION_TEST_PREBUILT="1",CARGO_NET_OFFLINE="true")
    env.pop("RUST_TEST_THREADS",None)
    env.pop("EXACT_VERIFY_TEST_BINARY",None)
    with tempfile.TemporaryDirectory(dir=target.parent,prefix="hc") as tmp:
        root=Path(tmp)
        (root/"deps").mkdir()
        os.link(test,root/"deps/hosts_cli")
        os.link(cli,root/"exact")
        env["TMPDIR"]=tmp
        # support::isolated spawns --exact without --ignored. A parent
        # can succeed while the child executes zero cases. Run each
        # isolated child with its actual name and require one result.
        exe=root/"deps/hosts_cli"
        listing=subprocess.check_output([exe,"--ignored","--list"],env=env,text=True,cwd=tree/"session")
        cases=re.findall(r"^(.+): test$",listing,re.M)
        assert len(cases)==10
        result=dict(passed=0,failed=0,cases_failed=[],runs=[])
        for name in cases:
            cmd=["--exact",name,"--ignored","--test-threads=1"]
            p=subprocess.run([exe,*cmd],cwd=tree/"session",env=dict(env,EXACT_SESSION_CASE=name),
                             capture_output=True,text=True)
            match=re.search(r"^test "+re.escape(name)+r" \.\.\. (ok|FAILED)$",p.stdout,re.M)
            assert match and p.returncode==(0 if match[1]=="ok" else 101),p.stdout
            if p.returncode:
                result["failed"]+=1
                result["cases_failed"].append(name)
            else:
                result["passed"]+=1
            result["runs"].append(dict(command=f"EXACT_SESSION_CASE={name} hosts_cli "+" ".join(cmd),
                exit=p.returncode,output=(p.stdout+p.stderr).replace(tmp,"$TEMP").replace(str(tree),"$ORACLE")))
        print("hosts_cli hourly",result["passed"],"pass",result["failed"],"fail",flush=True)
        return result


def compare(stock,linked):
    Path("hosts.json").write_text(json.dumps(dict(stock=stock,linked=linked),indent=2)+"\n")
    assert stock["cases_failed"]==linked["cases_failed"]
    assert stock["passed"]==linked["passed"]>0
