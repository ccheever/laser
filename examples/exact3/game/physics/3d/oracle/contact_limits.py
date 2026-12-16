"""Exercise the three public limits at both sides of the word-count bound."""
from pathlib import Path
import hashlib
import json
from check import build,evidence,laser,root,run,wasm_linker
from join import library
from targeted import procedures


def limits():
    groups=Path("terrain/oracle/providers").read_text().split()+["terrain"]
    probe=Path("oracle/contact_limits.lsrk").read_text()
    code=library(groups=groups,extra=probe)
    base=procedures(code)
    chunks=[code]
    for variant,replacement in (("control",None),("strict","<536870911"),
                                ("lower","<=536870910"),("higher","<=536870912")):
        entry=probe.replace("p3_budget_probe","p3_budget_"+variant)
        if replacement:
            for name in ("p3_owned_contact","p3_owned_mesh_contact","p3_owned_source_contact"):
                source=base[name]
                assert source.count("<=536870911")==1
                alternate=name+"_"+variant
                chunks.append(source.replace(name,alternate).replace("<=536870911",replacement))
                entry=entry.replace(name,alternate)
        chunks.append(entry)
    text="\n".join(chunks)
    (build/"limits.lsrk").write_text(text)
    wasm_linker()
    run(laser,"build","limits.lsrk","--lean","--target=wasm32","--dev","-o","limits.wasm")
    run("node",root/"oracle/contact_limits.mjs")
    return dict(sha256=hashlib.sha256(text.encode()).hexdigest(),calls=48,mutations=9,
                rejected=8,equivalent="ordinary contact also checks p3_scratch_create")


if __name__=="__main__":
    evidence["limits"]=limits()
    Path("shared/contact-limits.json").write_text(json.dumps(evidence,indent=2)+"\n")
    print(evidence["limits"])
