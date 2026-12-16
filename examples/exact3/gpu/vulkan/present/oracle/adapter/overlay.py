"""Install the adapter in a disposable GPU workspace."""
from pathlib import Path
import re

def overlay(source, controls):
    entries={}
    source+=Path("oracle/adapter/payload.in").read_text()
    if not controls:
        # Only the negative-control binary needs the old representation
        # to install the unchanged Rust methods one at a time.
        old="pub pictures: BTreeMap<u32, Picture>,\n    order: Vec<u32>,"
        assert source.count(old)==1
        source=source.replace(old,"pub pictures: PackedPictures,")
        source=source.replace("for id in batch.pictures.keys()","for ref id in batch.pictures.keys()")
        assert source.count("pub skipped: Vec<u32>,")==1
        source=source.replace("pub skipped: Vec<u32>,","pub skipped: PackedSkips,")
        assert source.count("faults: Vec<(u32, String)>,")==1
        source=source.replace("faults: Vec<(u32, String)>,","faults: PackedFaults,")
        source+=Path("oracle/adapter/packed.in").read_text()
    for part in Path("oracle/adapter/bodies.in").read_text().split("// METHOD ")[1:]:
        signature,body=part.split("\n",1)
        body="\n".join(line.replace("// CONTROL " if controls else "// PACKED ","")
                        for line in body.splitlines() if ("// PACKED " if controls else "// CONTROL ") not in line)
        assert source.count(signature)==1, signature
        start=source.index("{",source.index(signature))+1
        indent=signature[:len(signature)-len(signature.lstrip())]
        end=source.index("\n"+indent+"}",start)
        key=re.search(r"fn (\w+)",signature)[1]
        called=sorted(set(re.findall(r"bridge::(gv_\w+)",body)))
        assert called
        for entry in called:
            entries.setdefault(entry,[]).append(key)
        if controls:
            guards=' || '.join('std::env::var("GV_ORIGINAL").as_deref()==Ok("'+entry+'")' for entry in called)
            body="if "+guards+" {"+source[start:end]+"\n} else {\n"+body+"\n}"
        source=source[:start]+"\n"+body+source[end:]
    source+="""
fn policy_status(code:u64)->SurfaceStatus {
    match code {0=>SurfaceStatus::Ready,1=>SurfaceStatus::Rebuild,2=>SurfaceStatus::Lost,_=>unreachable!()}
}
"""
    return source,entries
