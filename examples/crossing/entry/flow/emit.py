"""Emit an executable counterpart of the checked graph for the transfer test."""
from graph import require


def function(g, code, name, start):
    init = "w[1]=mode;" if len(g.inputs) == 2 else ""
    lines = [f"""
#[inline(always)]
#[allow(unused_assignments, unused_variables, unused_mut)]
fn {name}<const M:u8>(rows:&mut [&mut [u32]], seed:u32, mode:u32,
    trace:&mut Vec<Visit>, modules:&[IrModule])->u32 {{
    let mut w=[0u32;{len(g.words)}];
    w[0]=seed;
    {init}
    let mut pc={start};
    loop {{
        match pc {{"""]
    for i, node in enumerate(code):
        nums = g.encode(node)
        if node.op == "copy":
            d, x, k = nums
            stmt = f"w[{d}]=w[{x}];pc={k};"
        elif node.op == "return":
            stmt = f"return w[{nums[0]}];"
        elif node.op == "branch":
            x, j, k = nums
            stmt = f"pc=if w[{x}]==0 {{{j}}} else {{{k}}};"
        else:
            d, leaf, root, arg, k = nums
            stmt = f"w[{d}]=invoke::<M,{leaf}>(rows,{root},w[{arg}],trace,modules);pc={k};"
        lines.append(f"            {i} => {{ {stmt} }}")
    return "\n".join(lines)+"\n            _=>unreachable!(),\n        }\n    }\n}\n"


def emit(g, rows, name):
    base = [("region","left"), ("region","right"), ("word","seed")]
    require(g.params in (base, base+[("word","mode")]), "timing harness signature")
    require(g.slots == {x:i for i,x in enumerate(["brighten","sweep"]) if x in g.leaves},
            "timing controls")
    text = f'const CALLER:&str="{name}";\nunsafe extern "C" {{\n'
    text = f"const INPUTS:usize={len(g.params)};\n" + text
    for i, row in enumerate(rows):
        symbol = row["symbol"]
        require(symbol.startswith("_") and symbol.isascii() and symbol.isidentifier(), "symbol")
        text += f'    #[link_name="{symbol[1:]}"] fn selected{i}(x:Edit,v:u32,out:*mut u32)->u32;\n'
    text += "}\n"
    plan = function(g,g.physical,"client",0)
    return text + function(g,g.source,"oracle",len(g.source)-1) + plan
