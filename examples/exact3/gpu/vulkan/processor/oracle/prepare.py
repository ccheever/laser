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
    return source
