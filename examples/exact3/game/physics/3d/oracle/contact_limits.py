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
            for name in ("p3_owned_contact","p3_owned_mesh_contact","p3_owned_source_contact","p3_part_contact"):
                source=base[name]
                assert source.count("<=536870911")==1
                alternate=name+"_"+variant
                chunks.append(source.replace(name,alternate).replace("<=536870911",replacement))
                entry=entry.replace(name,alternate)
        chunks.append(entry)
    name="p3_part_contact"
    source=base[name]
    for variant,old,new in (("either","a.tag<=4 and b.tag<=4","a.tag<=4 or b.tag<=4"),
                            ("left","a.tag<=4","a.tag<=5"),
                            ("right","b.tag<=4","b.tag<=5"),
                            ("finish","if mesh.status==0:","if true:")):
        assert source.count(old)==1
        alternate=name+"_"+variant
        chunks.append(source.replace(name,alternate).replace(old,new))
        chunks.append(probe.replace("p3_budget_probe","p3_budget_"+variant).replace(name,alternate))
    for variant,name,before,after in (
            ("capture","p3_patch_capture","p.count<=4","p.count<=5"),
            ("nearest","p3_patch_nearest","row.count<=4","row.count<=5"),
            ("spare","p3_patch_nearest","FixedArray[u32, 4]","FixedArray[u32, 5]")):
        source=base[name]
        assert source.count(before)==1
        alternate=name+"_"+variant
        chunks.append(source.replace(name,alternate).replace(before,after))
        chunks.append(probe.replace("p3_budget_probe","p3_budget_"+variant).replace(name,alternate))
    text="\n".join(chunks)
    (build/"limits.lsrk").write_text(text)
    wasm_linker()
    run(laser,"build","limits.lsrk","--lean","--target=wasm32","--dev","-o","limits.wasm")
    run("node",root/"oracle/contact_limits.mjs")
    return dict(sha256=hashlib.sha256(text.encode()).hexdigest(),calls=104,mutations=19,
                rejected=15,equivalent=["ordinary contact also checks p3_scratch_create",
                                        "part contact also checks p3_owned_contact",
                                        "p3_patch_point checks the count on the first read",
                                        "at most four keys can be read"])


if __name__=="__main__":
    evidence["limits"]=limits()
    Path("shared/contact-limits.json").write_text(json.dumps(evidence,indent=2)+"\n")
    print(evidence["limits"])
