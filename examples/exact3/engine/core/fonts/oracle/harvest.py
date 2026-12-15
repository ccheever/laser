from pathlib import Path
import shutil

def prepare(rust, group, generated, run):
    for name in ("face","range"):
        shutil.copyfile(rust/f"engine/core/src/style_ir/{name}.rs", f"private_{name}.rs")

required=["core_range_font_size","core_font_points","core_em_length","core_face_wire_size","core_face_encode"]
