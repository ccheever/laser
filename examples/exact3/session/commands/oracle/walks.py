"""Separate observation pass. Ordinary package tests still use exact directly."""
import json, os, re, shutil, subprocess
from pathlib import Path


def observe(tree,env,target):
    root=target/(tree.name+"-observe")
    if root.exists(): shutil.rmtree(root)
    (root/"deps").mkdir(parents=True)
    subprocess.run(["rustc","-O","--edition=2021","oracle/observe.rs","-o",root/"exact"],check=True)
    cmd=["cargo","test","--offline","--locked","-p","exact-session","--test","notes_cli","--test","interfaces_cli","--no-run","--message-format=json"]
    data=subprocess.check_output(cmd,cwd=tree,env=env,text=True)
    observed={}
    for line in data.splitlines():
        obj=json.loads(line)
        if not obj.get("executable"): continue
        name=obj["target"]["name"]
        if name not in ("notes_cli","interfaces_cli"): continue
        executable=root/"deps"/name
        os.link(obj["executable"],executable)
        records=root/name
        records.mkdir()
        completed=subprocess.run([executable,"--include-ignored","--test-threads=1"],cwd=tree/"session",
            env=dict(env,SES_CLI_BINARY=str(target/"debug/exact"),SES_CLI_CAPTURE=str(records)),
            capture_output=True,text=True)
        (target/(tree.name+"-"+name+"-observed.log")).write_text(completed.stdout+completed.stderr)
        rows=[]
        for path in sorted(records.iterdir()):
            words,data=path.read_bytes().split(b"\0\0",1)
            argv=words.decode().split("\0")
            if argv[0]=="ops":continue
            e=json.loads(data)
            r=e.get("result") or {}
            ids=[d["id"] for d in e.get("findings",[])]
            keys=("url","cancelled","texts","session","closed","unsaved","applied")
            fields={k:r[k] for k in keys if k in r and (k!="session" or argv[0]=="close")}
            for k in ("released","outstanding"):
                if k in r:fields[k]=[[item["ticket"],item["method"],item["url"]] for item in r[k]]
            # The digest and journal name are private to the temporary copy.
            argv=[re.sub(r"^(\d+)\.[0-9a-f]{16}$",r"\1.<digest>",a) for a in argv]
            cp=r.get("checkpoint","").split(".")[0]
            rows.append([argv,e["verdict"],cp,ids,fields])
        passed=re.findall(r"^test (.*?) \.\.\. ok$",completed.stdout,re.M)
        failed=re.findall(r"^test (.*?) \.\.\. FAILED$",completed.stdout,re.M)
        assert passed and rows and completed.returncode==(101 if failed else 0)
        observed[name]=dict(rows=rows,passed=passed,failed=failed,exit=completed.returncode,
            output=completed.stdout.split("\nfailures:\n",1)[-1].replace(str(tree),"$ORACLE").replace(str(target),"$TARGET") if failed else "")
        print(name,len(rows),"observed",len(passed),"pass",len(failed),"fail",flush=True)
    assert set(observed)=={"notes_cli","interfaces_cli"}
    return observed
