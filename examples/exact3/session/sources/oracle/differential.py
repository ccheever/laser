"""Build the real overlays beside stock Rust. Refuse each missing K call."""
import json
import subprocess
import resource
from pathlib import Path
import re
import shutil
from adapter.install import authored, provenance


def compare(run,tree,target,dest,*,quick=False):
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
        (examples/f"{name}.rs").write_text(negative_control(name,files[name],tree))
    used=set(re.findall(r"(?:k|ses_bindings)::(ses_\w+)","\n".join(files.values())))
    # Do not let deletion of a call also delete its fault test. The
    # list is the independently observed inventory from the clean run.
    required=set(Path("oracle/required-entries.txt").read_text().splitlines())
    assert used==required,dict(removed=sorted(required-used),added=sorted(used-required))
    entries=[]
    def inject(match):
        if match[1] not in used:
            return match[0]
        entries.append(match[1])
        head=match[0].split("\n",1)[0]
        body=match[0][len(head):]
        assert "    Ok(out_ret)" in body
        alternate="!out_ret" if "Result<bool," in head else "if out_ret==0 {1} else {0}"
        after=(f"    if crate::SKIP.load(crate::Ordering::SeqCst)==1000+{len(entries)}"
                ' { eprintln!("replaced {}",stringify!('+match[1]+')); return Ok('+alternate+'); }')
        return (head+f"\n    if crate::SKIP.load(crate::Ordering::SeqCst)=={len(entries)}"
                ' { eprintln!("omitted {}",stringify!('+match[1]+')); return Ok(Default::default()); }'
                +body.replace("    Ok(out_ret)",after+"\n    Ok(out_ret)"))
    lib=re.sub(r"^pub fn (ses_\w+)\(.*?\) -> Result<.*?> \{[\s\S]*?^}",inject,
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
    output=run(target/"release/examples/ses_compare",*(["--quick"] if quick else [])).splitlines()
    assert output[1:]==entries,output
    results=json.loads(output[0])
    assert results["iterations"]>=(2048 if quick else 1_000_000) and 0<results["stale"]<results["iterations"]
    assert all(results[k]==results["iterations"] for k in ("chains","imports","labels","aliases","slices","positions","caller_paths","shift_graphs","queries"))
    results["adapter_skips_rejected"]=output[1:]
    results["adapter_replacements_rejected"]=output[1:]
    refused=[]
    for entry in ("ses_sources_imports","ses_sources_caller"):
        cmd=[str(target/"release/examples/ses_compare"),"--substitute",entry]
        out=subprocess.run(cmd,capture_output=True,text=True)
        assert out.returncode!=0 and f"missed replaced {entry}" in out.stderr and "stock fallback" in out.stderr,out.stderr
        refused.append(entry)
    results["stock_fallbacks_rejected"]=refused
    results["stock_fallback_commands"]=["$CARGO_TARGET_DIR/release/examples/ses_compare --substitute "+e for e in refused]
    print(results,flush=True)
    return results


def overflow(run,tree,dest):
    stock=(tree/"session/src/authored.rs").read_text()
    shim=Path("oracle/adapter/shift.rs").read_text()
    source=dest/"overflow.rs"
    body='#[path="sources.rs"] mod k;\n'+Path("oracle/overflow.rs").read_text()
    body+=stock[stock.index("fn offset("):stock.index("/// A checked single literal")]
    for name,text in (("Stock",stock),("Adapter",shim)):
        body+=f"struct {name};\nimpl {name} {{\n"
        body+=text[text.index("    pub fn range("):text.index("    pub fn new(",text.index("    pub fn range("))]+"}\n"
    source.write_text(body)
    stats=[]
    for checks,debug in (("yes","no"),("no","yes")):
        run("rustc","--edition=2021","-Awarnings","-O","-Coverflow-checks="+checks,
            "-Cdebug-assertions="+debug,source,f"-Lnative={dest}","-lstatic=sources","-o",dest/"overflow")
        cases,panics=map(int,run(dest/"overflow").split())
        assert cases>0 and (panics>0)==(checks=="yes")
        stats.append(dict(overflow_checks=checks,debug_assertions=debug,cases=cases,panics=panics))
    print("Shift::range",stats,flush=True)
    return stats

def negative_control(module,body,tree):
    # Only the differential example receives these alternate bodies. The
    # challenge must reject a real K call followed by the stock result.
    if module=="authored":
        stock=(tree/"session/src/authored.rs").read_text()
        start=stock.index("        self.contracts()",stock.index("pub fn local_imports("))
        end=stock.index("\n    }",start)
        expr=stock[start:end].replace("&self.root)","self.root())")
        marker="            if n == -1 {"
        assert body.count(marker)==1
        return body.replace(marker, '            if crate::fallback("ses_sources_imports") { return '+expr+'; }\n'+marker)
    call=body.index("match k::ses_sources_caller(")
    end=body.index("\n            {",call)
    return (body[:call]+"let code = "+body[call+6:end]+""";
            if crate::fallback("ses_sources_caller") {
                return exact_session::Provenance::enclosing_callers(engine,use_id);
            }
            match code"""+body[end:])
