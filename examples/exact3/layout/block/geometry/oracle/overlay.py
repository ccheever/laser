"""Install recorders or replace just the functions that have a K body."""
from pathlib import Path
import re

here = Path(__file__).resolve().parent
ops = {
    "logical": {
        "physical_axis_sides": "[1,writing.mode as u32,raw(s.top),raw(s.right),raw(s.bottom),raw(s.left)]",
        "axis_side_indices": "[2,writing.mode as u32]",
        "logical_size": "[3,writing.mode as u32,raw(size.width),raw(size.height)]",
        "physical_size": "[4,writing.mode as u32,raw(inline),raw(block)]",
        "final_physical_size": "[5,writing.mode as u32,raw(logical_inline),raw(logical_block)]",
        "physical_child_origin": "[6,writing.mode as u32,raw(parent_physical.width),raw(child_physical.width),raw(logical_inline_from_low),raw(logical_block_from_start)]",
        "physical_static_point": "[7,writing.mode as u32,raw(parent_physical.width),raw(rect_size.width),raw(logical_inline_from_low),raw(logical_block_from_start)]",
        "is_orthogonal": "[8,parent.mode as u32,child.mode as u32]",
        "physical_shift_to_logical": "[9,writing.mode as u32,raw(delta.x),raw(delta.y)]",
        "orthogonal_child_space": "geo::space_inputs(parent_writing,parent_basis,parent_available,child_writing,env)",
    },
    "geometry": {
        "join": "[11,raw(a.positive),raw(a.negative),raw(b.positive),raw(b.negative)]",
        "margin": "[12,raw(a.positive),raw(a.negative),raw(b)]",
        "sum": "[13,raw(s.positive),raw(s.negative)]",
        "positioned": "[14,s.position as u32]",
        "separate": "geo::shape(s)",
        "solver": "[16,s.display as u32]",
        "is_inline": "[17,s.display as u32,s.position as u32,s.float as u32,s.clear as u32]",
        "point": "[18,raw(x),raw(y)]",
        "translate": "[19,raw(p.x),raw(p.y),raw(d.x),raw(d.y)]",
        "left": "[20,side as u32,dir as u32]",
        "clears": "[21,clear as u32,on_left as u32,dir as u32]",
    },
}


def install(work, record):
    folder = work/"layout/block/src"
    lib = folder/"lib.rs"
    lib.write_text(lib.read_text()+"\nmod geo;\n")
    common=(here/"adapter/geo.rs").read_text()
    if record:
        common+=(here/"record.rs").read_text()+(here/"extended.rs").read_text()
    else:
        common+=(here/"adapter/invoke.rs").read_text()
    (folder/"geo.rs").write_text(common)
    for module, functions in ops.items():
        path=folder/(module+".rs")
        src=path.read_text()
        for name, args in functions.items():
            m=re.search(r"(?m)^pub(?:\(crate\))? fn "+name+r"\(",src)
            start=src.index("{",m.end())
            end=src.index("\n}",start)
            body="use crate::geo::{self,raw};\n" if "raw(" in args else "use crate::geo;\n"
            if record:
                body+="let v=(|| {"+src[start+1:end]+"\n})();\ngeo::record(&"+args+",v)"
            else:
                body+="geo::call(&"+args+")"
            src=src[:start+1]+body+src[end:]
        path.write_text(src)
