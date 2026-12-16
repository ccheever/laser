"""An incorrect K answer must change the already passing interface test."""
from hashlib import sha256
import os
import shlex
import shutil
import subprocess
from adapter.install import prepare
from results import summarize
from live import exercise


def perturbed(run,tree,dest,exe,temp):
    work=dest/"perturbed"
    work.mkdir(exist_ok=True)
    for name in ("board","types","inspect_model"):
        shutil.copyfile(dest/(name+".lsrk"),work/(name+".lsrk"))
    code=(dest/"inspect.lsrk").read_text()
    original="return ses_inspect_parse(s:, provenance: false)"
    assert code.count(original)==1 and code.count('b"no node is selected"')==1
    code=code.replace(original,'if base_compare(a: s, b: b"badge.contract:5")==0: return ses_inspect_parse(s: b"", provenance: false)\n\t'+original)
    code=code.replace('b"no node is selected"','b"inspection negative control"')
    (work/"inspect.lsrk").write_text(code)
    run(os.environ["LASER"],"build","inspect.lsrk","--lean","--release","--emit-abi",".","--static-lib","libinspect.a",cwd=work)
    overlay=work/"overlay"
    prepare(tree,overlay,work,run)
    # The package fingerprint must differ from stock and the ordinary
    # overlay. Cargo does not include RUSTC_WRAPPER's extra arguments.
    marker=overlay/"compile.json"
    marker.unlink(missing_ok=True)
    opts=["--offline","--locked","--config","profile.dev.package.exact-session.codegen-units=191"]
    run("cargo","build",*opts,"-p","exact-cli","--bins",cwd=tree)
    assert marker.is_file(), "Cargo reused a different inspection overlay"
    symbols=subprocess.check_output(["nm",exe],text=True)
    for entry in ("ses_lookup","ses_inspect_debug_page","ses_inspect_link_plan","ses_inspect_pretty_page"):
        assert "laser_"+entry in symbols,entry
    name="shared_declaration_lookup_reports_both_use_ids"
    cmd=["cargo","test",*opts,"-p","exact-session","--test","interfaces_cli","--","--exact",name]
    print("perturbed",shlex.join(cmd),flush=True)
    p=subprocess.run(cmd,capture_output=True,cwd=tree,text=True)
    log=p.stdout+"\n"+p.stderr
    (dest/"perturbed.log").write_text(log)
    assert str(overlay/"session/tests/interfaces_cli.rs") in log,log[-1800:]
    row=dict(command=shlex.join(cmd),exit=p.returncode,
             k_sha256=sha256(code.encode()).hexdigest(),compiled_overlay=True)
    summarize(log,row,True,dest,tree,temp)
    assert p.returncode==101 and row["failures"]==[name],log[-1500:]
    assert "badge.contract:5" in row["output"] and "is no source place" in row["output"],row["output"]
    row["live"]=exercise(exe,tree,temp,perturbed=True)
    return row
