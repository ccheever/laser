"""Keep the exact transitive vendor declarations used by landed groups."""
import re
from pathlib import Path

math = Path("vendor/game/math")
core = Path("vendor/game/physics/core")
data=Path("vendor/game/data")
spatial=Path("vendor/game/spatial")

def schema():
    return "\n".join((p / "types.lsrk").read_text() for p in (math, core, Path(".")))

def headers():
    return "\n".join(re.findall(r"(?m)^pub record P3\w+:\n(?:\t[^\n]+\n)+",
                                Path("types.lsrk").read_text()))

def paths(group):
    root=Path(group)
    entries=[line.strip() for line in (root/"join").read_text().splitlines()
             if line.strip() and not line.lstrip().startswith("#")]
    assert entries and len(entries)==len(set(entries)),group
    result=[]
    if group=="broad":
        result.append(Path("shared/proxy.lsrk"))
        result.append(Path("shared/slots.lsrk"))
        result.extend([Path("shared/tree_nodes.lsrk"),Path("shared/tree_hits.lsrk"),Path("shared/adjacent.lsrk"),Path("shared/overlaps.lsrk"),Path("shared/links.lsrk"),Path("shared/known.lsrk"),Path("shared/worklists.lsrk")])
    if group in ("bodies","solver"):
        result.append(Path("shared/body.lsrk"))
    if group=="solver":
        result.append(Path("shared/solver_bodies.lsrk"))
        result.append(Path("shared/sweeps.lsrk"))
    if group=="geometry":
        result.extend(Path("shared",name+".lsrk") for name in
                      ("body","geometry","proxy","shape_spans","mesh_view","regions"))
        result.append(Path("shared/scratch.lsrk"))
        result.append(Path("shared/part.lsrk"))
        result.append(Path("shared/patch.lsrk"))
    if group=="terrain":
        result.extend([Path("shared/geometry.lsrk"),Path("shared/part_walk.lsrk")])
    for item in entries:
        p=root/item
        assert p.resolve().is_relative_to(root.resolve()) and p.suffix==".lsrk",p
        result.append(p)
    return result

def library(extra="",groups=("rotation",),exchange=False):
    parts = list(dict.fromkeys(item for group in groups for item in paths(group)))
    # The isolated geometry exchange supplies the six public declarations
    # itself beside the consumer. The production closure owns them once.
    if "p3_gt_directory(" in extra and "broad" not in groups:
        supplied={"body","geometry","proxy","shape_spans","mesh_view","regions"}
        parts=[p for p in parts if p.parent!=Path("shared") or p.stem not in supplied]
    if exchange:
        assert {"geometry","mesh","terrain"}<=set(groups)
        parts.extend(sorted(Path("mesh/exchange").glob("*.lsrk")))
    if "convex" in groups:
        # The open source facet uses the same expansion as mesh sealing.
        parts=list(dict.fromkeys([Path("mesh/normal.lsrk"), *parts]))
    # The single-file release join has no module boundary. Only its CPU/wasm
    # entry points are exported. Arena loans must remain internal on Wasm.
    def source(p):
        code=p.read_text()
        if p.parent==Path("mesh/exchange"):
            for module,names in re.findall(r'(?m)^from "(\w+.lsrk)" import (.+)$',code):
                provider=Path("shared")/module
                assert provider in parts
                for name in names.split(", "):
                    assert re.search(r"(?m)^pub (fn|record) "+name+r"\b",provider.read_text()),name
            code=re.sub(r'(?m)^from "[^"]+" import .+\n', "", code)
        if p.parent==Path("shared"):
            code=code.replace('from "links.lsrk" import P3JointLink\n', "")
            code=code.replace('from "proxy.lsrk" import P3ProxyRow, p3_proxy_create\n', "")
            code=code.replace('from "body.lsrk" import P3BodyRow, p3_body_edit\n', "")
            code=re.sub(r'(?m)^from "geometry.lsrk" import P3GeometryRow\n', "", code)
            code=re.sub(r"(?m)^pub (?=fn [^\n]+Arena\[)", "", code)
        return code
    body = "\n".join(source(p) for p in parts)
    if "broad" in groups:
        # The core provider's numeric set is self-contained. Keep
        # its page functions private in this production library.
        pages=Path("vendor/game/core/pages")
        for name in ("pool","cursor","index","rows","map"):
            provider=(pages/(name+".lsrk")).read_text()
            body+="\n"+provider.replace("@export_abi\n","").replace("pub fn ","fn ")
    if "geometry" in groups:
        from contact_arenas import contact_arenas
        body+="\n"+contact_arenas(body,"terrain" in groups)
    deps = {}
    for module, files in [(math, ["turn", "scalar", "shader_fns", "mix", "vector", "power"]), (core, ["math", "wide", "lanes", "tier_sweep_paths", "boundary", "batches", "admission", "schema", "cold", "tier_inputs", "query/geometry"]), (spatial, ["shape"]), (data, ["codec","digest","shape"])]:
        for name in files:
            source = (module / (name + ".lsrk")).read_text()
            for part in re.split(r"(?m)(?=^(?:pub )?fn )", source):
                match = re.match(r"(?:pub )?fn (\w+)", part)
                if match:
                    assert match[1] not in deps
                    deps[match[1]] = part.removesuffix("@export_abi\n")
    def calls(s):
        return set(re.findall(r"\b(?:gm|pc|game_space|gd)_\w+(?=\()", s))
    used = calls(body+extra)
    while unseen := set().union(*(calls(deps[f]) for f in used)) - used:
        used.update(unseen)
    types = [schema()]
    if {"gm_min","gm_max"} & used:
        tie,=re.findall(r"(?m)^const GM_RIGHT_TIE:.*$", (math/"shared/lerp.lsrk").read_text())
        types.append(tie)
    if "pc_sweep_domain" in used:
        limits=re.findall(r"(?m)^const PC_SWEEP_(?:MIN|MAX)_.*$", (core/"admission.lsrk").read_text())
        assert len(limits)==4
        types.extend(limits)
    if "pc_row_kind" in used:
        types.append((core/"schema.lsrk").read_text().split("fn pc_row_kind(")[0])
    if "pc_contact_bias" in used:
        zero,=re.findall(r"(?m)^const PC_IEEE_ZERO:.*$", (core/"math.lsrk").read_text())
        types.append(zero)
    if any(f.startswith("gd_") for f in used):
        types.append((data/"types.lsrk").read_text())
        for filename in ("text.lsrk","shape.lsrk"):
            types.extend(re.findall(r"(?m)^const GD_(?:NONE|MAX):.*$", (data/filename).read_text()))
    if any(f.startswith("game_space_") for f in used):
        types.append((spatial/"types.lsrk").read_text())
    return "\n".join([*types, *(v for k, v in deps.items() if k in used), body])

if __name__ == "__main__":
    print(library())
