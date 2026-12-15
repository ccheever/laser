"""Ask the original build script about every combination of its seven switches."""
import os, re, subprocess
import matrix, fixtures, rules, cache
from pathlib import Path

def flags(tree,work,items,evidence,run,args,cargo):
    program=matrix.emit(work,run) if run else None
    assert rules.declarations(tree)==Path("rules.lsrk").read_text(), "admission.in inputs drifted"
    if program:
        assert cache.regenerate(program,run)==Path("schema.lsrk").read_text(), "regenerate admission cache"
    outputs=[]
    rows=0
    build,=[r["filenames"][0] for r in items if "exact-core-plan" in r.get("package_id","") and
            r.get("target",{}).get("kind")==["custom-build"]]
    out=work/"reference-flags"
    out.mkdir(exist_ok=True)
    env={k:v for k,v in os.environ.items() if not k.startswith("CARGO_CFG_EXACT_")}
    env["OUT_DIR"]=str(out)
    switches="NATIVE SCENE_ADMISSION CANVAS_FIELD_EVENTS CANVAS_IMAGES VECTORS VECTOR_IMAGES CORE_NO_STD".split()
    records=[]
    for mask in range(128):
        active={"CARGO_CFG_EXACT_"+k:"1" for i,k in enumerate(switches) if mask&(1<<i)}
        subprocess.run([build],cwd=tree/"engine/core-plan",env=env|active,stdout=subprocess.DEVNULL,check=True)
        a=(out/"admission.rs").read_text()
        c=(out/"catalog.rs").read_text()
        outputs.append(c+a)
        suffix=re.search(r'CATALOGUE: &str = "(.*)";',c)[1]
        roles=c.split("pub const ROLES:")[1].split("];")[0]
        carried=dict(re.findall(r"^\((\d+), (\d+)\),",a.split("const CARRIED:")[1].split("];")[0],re.M))
        reader=dict(re.findall(r"^(\d+) => (\d+),",a.split("fn native_reader(")[1].split("_ =>")[0],re.M))
        nums=[mask,int("IMAGE_NODES: bool = true" in c),int('("node.Head",' in a),
              int('("node.Image",' in a),int('("prop.imageSource",' in a),int('("image",' in roles),
              int(re.search(r'\("alert", (\d+)\)',roles)[1]),int("KEYBOARDS:" in c)]
        nums.extend(int(carried.get(str(k),4294967295)) for k in (72,114,266))
        nums.extend(int(reader.get(str(k),0)) for k in (57,114))
        support=a.split("const SUPPORT:")[1].split("];")[0]
        nums.append(len(re.findall(r'^\("',support,re.M)))
        for kind in ("Circle","Ellipse","Group","Line","Path","Polygon","Polyline","Rect"):
            nums.append(int(f'("node.Svg{kind}", Node(LayoutKind::Metadata))' in support))
        records.append("target\t"+suffix+"\t"+"\t".join(map(str,nums))+"\n")
    evidence["rungs"]["2"].append(dict(command="OUT_DIR=<scratch> build_script_build (oracle/flags.py)",combinations=len(records),switches=switches,exit=0))
    if program:
        # Mask 127 contains every lowering expression. Compile these against
        # the stock Rust enums once and use them for all ordered projections.
        packed=matrix.lowerings(outputs[-1],work,out,run,args,cargo)
        for mask,original in enumerate(outputs):
            rows+=matrix.compare(program,mask,original,packed)
        evidence["rungs"]["2"].append(dict(command="./matrix <mask> false false false (oracle/matrix.py)",combinations=len(records),tables=14,ordered_rows=rows,keys_only=[],compiled_lowerings=len(packed),regenerated_cache=True,exit=0))
    return "".join(records)+fixtures.harvest(build,work,env)
