import re
def specialize(constructors):
    text=constructors[constructors.index("pub fn pc_convex("):]
    text=text.replace("pub fn pc_convex(","fn p3_geo_convex(")
    text=text.replace("vertices: Slice[u64]","vertices: Arena[u64]").replace("topology: Slice[u32]","topology: Arena[u32]")
    text=text.replace("facets fuel, no_gc","facets fuel")
    return re.sub(r"(vertices|topology)\[([^\]]+)\]",r"\1.at(\2)",text)
