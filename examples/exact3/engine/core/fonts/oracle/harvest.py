from pathlib import Path
import shutil

def prepare(rust, group, generated, run):
    for name in ("face","range"):
        shutil.copyfile(rust/f"engine/core/src/style_ir/{name}.rs", f"private_{name}.rs")

    shutil.copyfile(generated/"fonts.rs","fonts.rs")
    source=(rust/"engine/core/src/style_ir/named.rs").read_text()
    style=(rust/"engine/core/src/style_ir.rs").read_text()
    def method(name):
        start=style.index("fn "+name+"(")
        return style[start:style.index("\n    }",start)+6]+"\n"
    Path("private_ext.rs").write_text("impl ComputedStyle {"+method("extension")+method("set_extension")+method("token")+"}\n")
    shutil.copyfile(rust/"engine/core/src/style_ir/typography.rs","private_typography.rs")
    font_start=source.index("pub struct FontStart")
    start=source.index("pub struct Start")
    Path("private_start.rs").write_text(
        "impl TextPresentation {"+method("own_weight")+"}\n"
        +"impl ComputedStyle {"+method("set_font")+method("set_font_points")+"}\n"
        +source[start:source.index("\n}",start)+2]
        +"\n#[derive(Clone, Copy, Default)]\n"
        +source[font_start:source.index("#[cfg(test)]",font_start)])
    Path("ramp.rs").write_text(source[source.index("fn ramp("):source.index("/// The size in points of the named style")])
    Path("private_marks.rs").write_text(source[source.index("fn cover("):source.index("/// Restyle each marked box")])
    run("rustc","--edition","2021","-O",group/"oracle/unicode.rs")
    tables=run("./unicode")
    committed=(group.parent/"vendor/base/text.lsrk").read_text().splitlines()
    assert len(tables.splitlines())==4 and all(line in committed for line in tables.splitlines())

dependencies=["vendor/base/"+f for f in ("text","fields","radix","ascii","number")]
required=["core_range_font_size","core_font_points","core_em_length","core_face_wire_size","core_face_encode"]
required+=["core_named_size","core_font_start_line_height"]
focus_keys={"face":["face"],"range":["range","em"],"schema":["schema"],"named":["named","leading","caps"],"typography":["transform","rows"],"literal":["words","snap"]}
focus_keys["value"]=["values","fraction"]
focus_keys["literal"].append("values")
native_cases=["marks","mark_budget","visit"]
focus_keys["held"]=native_cases
focus_keys["start"]=["start","column"]
required+=["core_named_start","core_literal_export"]
focus_keys["extensions"]=["extensions","extension_budget"]
native_cases=native_cases+focus_keys["extensions"]
