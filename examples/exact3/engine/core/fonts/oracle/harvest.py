from pathlib import Path
import shutil

def prepare(rust, group, generated, run):
    for name in ("face","range"):
        shutil.copyfile(rust/f"engine/core/src/style_ir/{name}.rs", f"private_{name}.rs")

    shutil.copyfile(generated/"fonts.rs","fonts.rs")
    source=(rust/"engine/core/src/style_ir/named.rs").read_text()
    Path("ramp.rs").write_text(source[source.index("fn ramp("):source.index("/// The size in points of the named style")])
    run("rustc","--edition","2021","-O",group/"oracle/unicode.rs")
    tables=run("./unicode")
    committed=(group.parent/"vendor/base/text.lsrk").read_text().splitlines()
    assert len(tables.splitlines())==4 and all(line in committed for line in tables.splitlines())

dependencies=["vendor/base/text"]
required=["core_range_font_size","core_font_points","core_em_length","core_face_wire_size","core_face_encode"]
required+=["core_named_size","core_font_start_line_height"]
