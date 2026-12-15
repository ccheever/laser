"""Build the real overlays beside stock Rust. Refuse each missing K call."""
import json
import resource
from pathlib import Path
import re
import shutil
from adapter.install import authored, provenance


def compare(run,tree,target,dest):
    resource.setrlimit(resource.RLIMIT_CORE,(0,resource.getrlimit(resource.RLIMIT_CORE)[1]))
    examples=tree/"session/examples"
    # The stock crate does not export advance_graph or contract_revision.
    # Load its unmodified module in the oracle for those two observations.
    body=(tree/"session/src/lib.rs").read_text()
    start=body.index("pub(crate) fn digest(")
    (examples/"private_digest.rs").write_text(body[start:body.index("\n}",start)+2]+"\n")
    files={}
    for name,replace in (("authored",authored),("provenance",provenance)):
        src=replace((tree/f"session/src/{name}.rs").read_text())
        files[name]=src.replace("use ses_bindings as k;","use crate::ses_bindings as k;").replace(
            "=ses_bindings::","=crate::ses_bindings::").replace("!ses_bindings::","!crate::ses_bindings::")
        (examples/f"{name}.rs").write_text(files[name])
    used=set(re.findall(r"(?:k|ses_bindings)::(ses_\w+)","\n".join(files.values())))
    entries=[]
    def inject(match):
        if match[1] not in used:
            return match[0]
        entries.append(match[1])
        return (match[0]+f"\n    if crate::SKIP.load(crate::Ordering::SeqCst)=={len(entries)}"
                ' { eprintln!("omitted {}",stringify!('+match[1]+')); return Ok(Default::default()); }')
    lib=re.sub(r"^pub fn (ses_\w+)\(.*?\) -> Result<.*?> \{",inject,
               (dest/"sources.rs").read_text(),flags=re.M)
    assert set(entries)==used and entries
    lib+=f"\npub const ENTRIES:&[&str]=&{json.dumps(entries)};\n"
    (examples/"ses_bindings.rs").write_text(lib)
    shutil.copyfile("oracle/manifest.rs",examples/"manifest.rs")
    shutil.copyfile("oracle/fixture.rs",examples/"fixture.rs")
    for name in ("compare","probes"):
        shutil.copyfile(f"oracle/{name}.rs",examples/f"ses_{name}.rs")
    run("cargo","rustc","--release","--offline","--locked","-p","exact-session","--example",
        "ses_compare","--",f"-Lnative={dest}","-lstatic=sources",cwd=tree)
    output=run(target/"release/examples/ses_compare").splitlines()
    assert output[1:]==entries,output
    results=json.loads(output[0])
    assert results["iterations"]>=1_000_000 and 0<results["stale"]<results["iterations"]
    results["adapter_skips_rejected"]=output[1:]
    print(results,flush=True)
    return results
