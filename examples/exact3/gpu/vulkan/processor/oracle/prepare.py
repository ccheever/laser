"""Overlay only processor support in the scratch GPU workspace."""
from pathlib import Path

def support(original, harvest):
    start = original.index("let counted = [0, 1].map(|counter| {")
    end = original.index("        let spent =", start)
    inner = original[original.index("{", start)+1:original.index("});", start)]
    for name in ["from", "to"]:
        inner = inner.replace(name+".counted[counter]", name)
    extra = "fn original_delta(from: Option<[u64;3]>, to: Option<[u64;3]>) -> Option<[u64;3]> {" + inner + "}\n"
    source = original[:start] + """let counted = [0, 1].map(|counter|
            perf_delta(from.counted[counter], to.counted[counter]));
""" + original[end:]
    prefix = source.index("use std::time")
    macro = Path("oracle/adapter/observe.in").read_text()
    source = source[:prefix] + macro + source[prefix:]
    if harvest:
        source += extra + Path("oracle/edges.in").read_text()
    return columns(source, harvest)

def replace_body(source, key, new):
    start = source.index(key)
    left = source.index("{", start)
    spaces = source[source.rfind("\n", 0, start)+1:start]
    end = source.index("\n" + spaces + "}", left) + len(spaces) + 2
    return source[:start] + new + source[end:]

def columns(source, harvest):
    keys = ["pub fn identities(", "pub fn ranked(", "fn exact(", "pub fn sampling_row("]
    for key in keys:
        if harvest:
            source = source.replace(key, key.replace("fn ", "fn original_"))
        else:
            source = replace_body(source, key, "const _: () = ();" if "ranked" not in key else "const UNUSED: () = ();")
    left = source.index("    let cycles = |of:")
    right = source.index(" else {", left)
    source = source[:left] + """    let (Some(ours), Some(reference)) = (cycle_column(read[0]), cycle_column(read[1]))""" + source[right:]
    source = source.replace("        exact(ours),","        ours,").replace("        exact(reference),","        reference,")
    if harvest:
        start = source.index("    let whole = |of:")
        end = source.index("    let cost = match", start)
        source += """
fn sampling_values(plain:&[Option<[u64;3]>], more:&[Option<[u64;3]>], times:u64, frames:u64) -> Option<[f64;3]> {
""" + source[start:end] + """
    let (plain, more) = (whole(plain)?, whole(more)?);
    let one = (more - plain) / times as f64;
    Some([one, plain, one / plain])
}
"""
    return source + Path("oracle/adapter/columns.in").read_text() + Path("oracle/adapter/topology.in").read_text()
