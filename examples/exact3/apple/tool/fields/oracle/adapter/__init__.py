from pathlib import Path
import re, shutil

def views():
    src=Path("../selection/oracle/adapter/views.rs").read_text()
    return src[:src.index("// cp_ancestor_nodes")]+src[src.index("pub fn display("):src.index("pub struct LinkView")]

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
