"""Differential for private route-name and capture predicates."""
from pathlib import Path
import json,os,re

def compiler_version(run):
    version=run(os.environ["LASER"],"--version").strip()
    match=re.search(r"\bgit=([a-f0-9]{40})\b",version)
    if not match: raise RuntimeError(f"Missing compiler revision: {version}")
    return match[1]

def compare(work,web,src,build,run,identity):
    # The Rust control may run for an hour before the first Laser call.
    # Record the actual binary even if a rollout replaced the launch pin.
    revision=compiler_version(run)
    if identity["compiler"]!=revision:
        identity["launch_pin"]=identity["compiler"]
        identity["compiler"]=revision
    import tempfile
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        from shutil import copy
        d=Path(tmp)
        for f in work.glob("*.lsrk"):
            if f.name!="regions.lsrk": copy(f,d)
        probe=src+"""
@export_abi
pub fn web_regions_capture_probe(pattern: Slice[u8]) -> bool:
	facets no_gc, fuel
	return web_regions_bound(pattern)
"""
        proof=build(d,probe)
        literal=(web/"literal_regions.rs").read_text()
        segment=literal[literal.index("    let path_segment ="):literal.index("    let route =")]
        body=literal[literal.index("name.bytes().enumerate()"):literal.index("\n    };\n    let alias =")]
        cold=(web/"region_cold.rs").read_text()
        i=cold.index("\n        .split('/')",cold.index("fn captured("))
        capture=cold[i:cold.index("\n}",i)]
        # Preserve the Rust predicates. Only the borrowed plan fields
        # are replaced by parameters of the generated driver.
        driver=("struct Route {notfound:bool}\nfn route(name:&str,path:&str,missing:bool)->bool{\n"
                "let r=Route{notfound:missing};\n"+segment+body+"\n}\n"
                "fn captured(path:&str)->bool{path"+capture+"\n}\n")
        (d/"paths.rs").write_text(driver+Path("oracle/paths.rs").read_text())
        run("rustc","--edition=2021","-O",d/"paths.rs","-L",d,"-lstatic=regions","-o",d/"paths")
        n=int(run(d/"paths"))
        assert n>=1_000_000
        provenance={key:identity[key] for key in ("compiler","exact3","rustc","host")}
        result=dict(provenance,command="./check.sh paths",probe_build=proof,per_entry=n,
                    entries=["literal_route","captured","draft_route_index"],seed="0xc01dcafe")
        Path("paths.json").write_text(json.dumps(result,indent=2)+"\n")
        print(result,flush=True)
