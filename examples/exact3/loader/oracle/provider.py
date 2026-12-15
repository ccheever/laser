"""Use the plan group's own decode path and typed row carrier in isolation."""
import json
from pathlib import Path
import re
import shutil
import sys

vendor=Path("vendor/plan")
adapter=vendor/"codec/oracle/adapter"

def source():
    # Keep the declaration closure of the exported decoder, in provider order.
    # No schema generator, catalog, encoder or adapter validation entry is linked.
    files=[vendor/p for p in Path("plan_modules").read_text().split()]
    entry=(adapter/"decode.lsrk").read_text().split("@export_abi\npub fn plan_adapter_validate")[0]
    # Ops 8 and 9 take their two input loans directly. The shared wrapper's
    # table and string-pool preamble is only used by its other operations.
    lookup=(vendor/"semantics/oracle/adapter/edits.lsrk").read_text()
    head=lookup[lookup.index("pub fn plan_semantics_lookup"):].splitlines()[0]
    entry+="\n@export_abi\n"+head+"\n\tfacets no_gc, fuel\n"
    entry+=lookup[lookup.index("\tif op==8:"):lookup.index("\tif op==10:")]+"\treturn PLAN_NONE\n"
    program="\n".join(re.sub(r"(?m)^from .* import .*\n","",f.read_text()) for f in files)+"\n"+entry
    blocks=re.split(r"(?m)(?=^(?:@export_abi\n)?(?:pub )?(?:fn|owner|const|record|sum) \w+)",program)
    definitions={}
    for block in blocks:
        match=re.match(r"(?:pub )?(?:fn|owner|const|record|sum) (\w+)",block)
        if match:
            assert match[1] not in definitions,match[1]
            definitions[match[1]]=block.replace("@export_abi\n","")
    todo=list(set(re.findall(r"\b\w+\b",entry)).intersection(definitions))
    used=set(todo)
    while todo:
        body=definitions[todo.pop()]
        new=set(re.findall(r"\b\w+\b",body)).intersection(definitions)-used
        todo.extend(new)
        used.update(new)
    return "\n".join(("@export_abi\n" if k in ("plan_adapter_decode","plan_semantics_lookup") else "")+v
                     for k,v in definitions.items() if k in used)

def install(rust,work):
    # The plan type has private fields. Add only its constructor to a copied
    # crate. All admission, offsets, allocation sizes and row values come from K.
    dest=work/"plan"
    if dest.is_symlink(): dest.unlink()
    elif dest.exists():
        assert dest.resolve().parent==work.resolve() and dest.resolve()!=(rust/"plan").resolve()
        shutil.rmtree(dest)
    shutil.copytree(rust/"plan",dest)
    sys.path.insert(0,str(adapter))
    from carriers import decode
    tables=json.loads((dest/"tables/format.json").read_text())["tables"]
    rows=decode(tables).split("    let bytes = if lent.is_some()")[1]
    constructor="""
impl Plan {
    /// Reconstruct the owned carrier from the plan decoder's published words.
    pub fn from_loader_k(w:&[u64], payload:&[u64], owned:&[u8]) -> Result<Self,PlanError> {
        use alloc::borrow::Cow;
        fn span(bytes:&[u8], word:u64) -> &[u8] {
            let at=word as u32 as usize;
            &bytes[at..at+(word>>32) as usize]
        }
        let lent: Option<&'static [u8]>=None;
        let bytes=owned;
""" + "    let label = " + rows.split("    let label = ")[1] + "}\n"
    lib=dest/"src/lib.rs"
    anchor='    include!(concat!(env!("OUT_DIR"), "/format.rs"));'
    assert lib.read_text().count(anchor)==1
    lib.write_text(lib.read_text().replace(anchor,anchor+"\n"+constructor))
    with (dest/"src/pool.rs").open("a") as out:
        out.write((adapter/"decoded_pool.rs").read_text())
