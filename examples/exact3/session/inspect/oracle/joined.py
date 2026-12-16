"""Test only this group's cases in the production session module on both targets."""
import csv
import json
import hashlib
import re
import shutil
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
from render import replay

here = Path.cwd()
tests = replay()
os.chdir(here.parent)
sys.path.insert(0, str(Path("oracle").resolve()))
from combined import assemble

laser = os.environ["LASER"]
target = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
with open("GROUPS.tsv") as table:
    groups = [Path(row["group"]) for row in csv.DictReader(table, delimiter="\t")]
names = [d.name for d in groups if (d/"sources.order").exists() or any(d.glob("*.lsrk"))]
subset = len(sys.argv)>1 and sys.argv[1]=="providers"
if subset:
    names=[g for g in names if g in ("checks","archive","sources","waits","carriers","transport","jobs","editing","selection","inspect")]
    assert {"transport","selection","inspect"}.issubset(names)
report = dict(groups=names, compiler_pin=os.environ["K_PIN"], commands=[])
output=here/("providers.json" if subset else "joined.json")
with tempfile.TemporaryDirectory(dir=target) as tmp:
    dest = Path(tmp)
    def run(*args):
        cmd = shlex.join(map(str,args)).replace(laser,"$LASER").replace(str(here),"$GROUP")
        report["commands"].append(cmd)
        print(cmd, flush=True)
        try:
            return subprocess.check_output(args, cwd=dest, text=True, env={**os.environ,"TMPDIR":tmp})
        except subprocess.CalledProcessError as error:
            log=target/("inspect_providers_failure" if subset else "inspect_joined_failure")
            log.mkdir(exist_ok=True)
            for source in dest.glob("*.lsrk"):
                shutil.copyfile(source, log/source.name)
            (log/"output.log").write_text(error.output)
            result=dict(ok=False,exit=error.returncode,command=cmd)
            try:
                data=json.loads(error.output)
            except json.JSONDecodeError:
                data={}
            result["diagnostics"]=data.get("entry_diagnostics",[])
            result["certification_errors"]=data.get("certification_errors",[])
            if not result["diagnostics"]:
                result["details"]=error.output[-1000:].replace(tmp,"$BUILD")
            report["failure"]=result
            report.pop("modules",None)
            output.write_text(json.dumps(report,indent=2)+"\n")
            print(result["diagnostics"][:3] or result.get("details"),flush=True)
            raise
    if "refreshed" in sys.argv[1:]:
        # A sibling's vendored input can lag upstream. Keep its normal
        # byte comparison and the ordinary joined command untouched.
        root=Path.cwd()
        inputs=["checks/vendor/contract/syntax/members/test_steps.lsrk"]
        inputs.extend("editing/vendor/forma/edit/"+name+".lsrk"
                      for name in ("packet","roles","declarations"))
        report["staged_providers"]={}
        for name in ("base","contract","plan","color","diag","engine","forma","kernel","num"):
            (dest/name).symlink_to(root.parent/name,target_is_directory=True)
        copy=dest/"session"
        shutil.copytree(root,copy,symlinks=True)
        for sibling in inputs:
            published=root.parent/sibling.split("/vendor/")[1]
            target_file=copy/sibling
            assert not target_file.is_symlink()
            report["staged_providers"][sibling]=dict(
                committed=hashlib.sha256(target_file.read_bytes()).hexdigest(),
                staged=hashlib.sha256(published.read_bytes()).hexdigest())
            shutil.copyfile(published,target_file)
        # The lead's root now has two producers for these declarations.
        # Deduplicate identical inputs and qualify the distinct offer type.
        shared={"contract/shared.lsrk":"editing/vendor/contract/cli/shared.lsrk"}
        for stem in ("writer","identity"):
            shared["host/"+stem+".lsrk"]="selection/closure/"+stem+".lsrk"
        if "hosting" in names:
            for stem in ("model","lib","selection"):
                shared["host/"+stem+".lsrk"]="hosting/joined/"+stem+".lsrk"
            host_order=copy/"hosting/sources.order"
            assert (copy/"hosting/joined/writer.lsrk").read_bytes()==(copy/"selection/closure/writer.lsrk").read_bytes()
            host_order.write_text(host_order.read_text().replace("joined/writer.lsrk\n",""))
            for path in ("operations","tables"):
                ops=copy/("hosting/"+path+".lsrk")
                ops.write_text(ops.read_text().replace("SesHostOffer","SesHostingOffer")
                               .replace("ses_host_link(","ses_hosting_link("))
            report["qualified"]=["hosting SesHostOffer","hosting ses_host_link"]
        for a,b in shared.items():
            assert (copy/"inspect"/a).read_bytes()==(copy/b).read_bytes(),a
        report["shared_providers"]=shared
        order=copy/"inspect/sources.order"
        order.write_text("".join(line for line in order.read_text().splitlines(True)
                                 if line.strip() not in shared))
        table=copy/"inspect/table_rows.lsrk"
        table.write_text(table.read_text().replace('"contract/shared.lsrk"','"cli_shared.lsrk"'))
        lookup=copy/"inspect/lookup.lsrk"
        hex_line=next(line for line in lookup.read_text().splitlines() if line.startswith("const HOST_HEX:"))
        assert hex_line in (copy/"selection/mount.lsrk").read_text().splitlines()
        lookup.write_text(lookup.read_text().replace(hex_line,""))
        try:
            os.chdir(copy)
            assemble(names,dest,report)
            # Editing also embeds part of schema. Keep private names
            # separate, including in the schema's own two test bodies.
            def qualify(text):
                return re.sub(r"\b(sc_|SC_)",r"inspect_\1",text)
            file=dest/"session.lsrk"
            prefix,separator,inspection=file.read_text().partition("// inspect\n")
            assert separator and names[-1]=="inspect"
            # These helpers were added to Forma after Editing captured
            # its dependency list. Keep the provider definitions verbatim.
            wide=Path("../forma/edit/wide.lsrk").read_text()
            helpers=wide[:wide.index("fn forma_edit_agree(")]
            report["forma_wide_prefix"]=hashlib.sha256(helpers.encode()).hexdigest()
            file.write_text(prefix+helpers+"\n"+separator+qualify(inspection))
            tests=qualify(tests)
            report["schema_prefix"]="inspect_"
            report["sha256"]=hashlib.sha256(file.read_bytes()).hexdigest()
        finally:
            os.chdir(root)
    else:
        assemble(names,dest,report)
    assert "git="+report["compiler_pin"] in run(laser,"--version")
    for arch in ("native64","wasm32"):
        v=json.loads(run(laser,"verify","session.lsrk","--target="+arch,"--lean","--json"))
        assert v["ok"] and v["lean_certify_ok"]
        n=v["lean_approved_sites"]
        report[arch]=dict(approved=n,residual=v["lean_total_sites"]-n)
    run(laser,"build","session.lsrk","--lean","--release","--emit-abi",".","--static-lib","libsession.a")
    run(laser,"build","session.lsrk","--lean","--release","--target=wasm32","-o","session.wasm")
    (dest/"suite.lsrk").write_text((dest/"session.lsrk").read_text()+"\n"+tests)
    r=json.loads(run(laser,"test","suite.lsrk","--pilot-fuel","300000000","--json"))
    assert r["ok"] and r["passed"]==tests.count("pub fn test_")
    assert set(r["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    assert [entry["status"] for entry in r["entries"]]==["complete"]
    run(laser,"build","suite.lsrk","--lean","--release","--target=wasm32","-o","suite.wasm")
    number=int(run("node",here/"oracle/wasm.js","suite.wasm"))
    assert number==r["passed"]
    report.update(arms=r["arms"],inspect_cases=r["passed"],inspect_wasm=number)
    print(report["groups"],number,flush=True)
    del report["modules"]
    output.write_text(json.dumps(report,indent=2)+"\n")
