from pathlib import Path
import re, shutil

def views():
    src=Path("../selection/oracle/adapter/views.rs").read_text()
    body=src[:src.index("// cp_ancestor_nodes")]+src[src.index("pub fn display("):src.index("pub struct LinkView")]

    # An oversized offset must fail before publication, never wrap.
    body,n=re.subn(r"(\w+(?:\.\w+)*\.len\(\)) as u32", r"checked_len(\1)", body)
    assert n==4 and "len() as" not in body
    return body+"""
pub fn checked_len(n:usize)->u32 {
    u32::try_from(n).expect("field plan length exceeds u32")
}
"""

def entries():
    return {re.search(r"pub fn (\w+)\(",body)[1]:body for body in Path("oracle/adapter/entries.rs").read_text().strip().split("\n\n")}

def install(tool,work,bypass=None):
    dest=tool/"src/selection.rs"
    source=dest.read_text()
    for name,body in entries().items():
        if name==bypass: continue
        start=source.index("pub fn "+name+"(")
        end=source.index("\n}",start)+2
        source=source[:start]+body+source[end:]
    dest.write_text(source+"\n"+Path("oracle/adapter/trace.rs").read_text())
    (tool/"src/selection/at_views.rs").write_text(views())
    with (tool/"src/lib.rs").open("a") as lib:
        lib.write("\nmod at_fields;\n")
    shutil.copyfile(work/"abi/fields.rs",tool/"src/at_fields.rs")
    shutil.copyfile("oracle/adapter/build.rs",tool/"build.rs")

def probe(tool):
    # Challenge the actual return path, even if the entry calls K and then
    # discards the answer. Only the throwaway probe build has this switch.
    import json
    shutil.copyfile("oracle/adapter/probe.rs",tool/"tests/fields_bridge.rs")
    (tool/"tests/fields_entries.inc").write_text(json.dumps(list(entries())))
    path=tool/"src/at_fields.rs"
    source=path.read_text()
    for name in entries():
        first=source.index("pub fn at_selection_"+name+"(")
        end=source.index("\n}",first)
        part=source[first:end]
        assert part.count("Ok(out_ret)")==1
        bad="u32::MAX" if name=="literal_string" else "!out_ret"
        fault='if std::env::var("FIELDS_FAULT").as_deref()==Ok("'+name+'") { return Ok('+bad+'); }'
        source=source[:first]+part.replace("Ok(out_ret)",fault+"\n    Ok(out_ret)")+source[end:]
    path.write_text(source)
