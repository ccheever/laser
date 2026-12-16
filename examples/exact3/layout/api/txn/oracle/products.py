import os, json, re, subprocess, sys
from pathlib import Path
from run import RUST, run

here=Path(__file__).resolve().parent
out=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"txn"
def cases():
    return [line.split() for line in (here/"products.txt").read_text().splitlines()]

def replay():
    tests=[]
    for i,(name,argc,x,y,*more) in enumerate(cases()):
        call=f"la_txn_{name}()"
        test=f"pub fn test_la_txn_product_{i}() -> bool:\n\tfacets fuel\n"
        if name=="seeded_leaf_storage":
            test+="\tvar dst: FixedArray[u32, 3]=fixed_new()\n"
            call=f"la_txn_{name}(argc: {argc}, edit extra: dst.as_mut_slice())"
        test+=f"\tif {call}!={(int(x)*64<<32)+int(y)*64}: return false\n"
        if name=="seeded_leaf_storage":
            test+=f"\tif dst[0]!={int(bool(more))}: return false\n"
            for j,v in enumerate(more,1): test+=f"\tif dst[{j}]!={v}: return false\n"
        tests.append(test+"\treturn true\n")
    # Exercise the typed adapter projection against the recorded product
    # dimensions, including in a focused fault run of common.lsrk.
    for name,argc,x,y,*_ in cases():
        if name=="no_leaf":
            tests.append(f"""pub fn test_la_txn_common_output() -> bool:
\tvar row: FixedArray[u64, 4]=fixed_new()
\tif not la_txn_fixed_frame(index: 0, generation: 1, space: 0, epoch: 1, edit fields: row.as_mut_slice()): return false
\treturn row[3]=={(int(x)*64<<32)+int(y)*64}
""")
    return "\n".join(tests)

def check():
    cmd=["cargo","build","--offline","--locked","--release","-p","exact-layout","--examples","--message-format=json"]
    raw=run(*cmd,cwd=RUST,capture=True)
    bins={x["target"]["name"]:x["executable"] for x in map(json.loads,raw.splitlines()) if x.get("executable")}
    symbols={}
    objects=[out/"libtxn.a"]
    commands=[" ".join(cmd)]
    if sys.platform.startswith("linux"):
        # Keep the normal archive for the Rust and ABI checks. ELF linkers
        # collect sections, so isolate each generated function and datum.
        # Resolve calls into tree.c and the other generated modules
        # from the very same build. The entry object precedes the
        # archive so its unsectioned counterpart is never extracted.
        obj=out/"txn_sections.o"
        objects.insert(0,obj)
        cc=["clang","-std=c11","-O3","-fno-strict-aliasing","-ffp-contract=off","-fno-fast-math","-ffunction-sections","-fdata-sections"]
        run(*cc,"-I",out,"-c",out/"txn.c","-o",obj)
        commands.append(" ".join(cc)+" -I . -c txn.c -o txn_sections.o")
    for name,flag in [("no_leaf","FIXED"),("seeded_leaf_storage","SEED"),("with_leaf","LEAF")]:
        strip="-Wl,-dead_strip" if sys.platform=="darwin" else "-Wl,--gc-sections"
        run("clang","-O3","-ffp-contract=off","-I",out,here/"product.c","-D"+flag,*objects,strip,"-lm","-o",out/name)
        text=run("nm","--defined-only",out/name,capture=True)
        (out/(name+".nm")).write_text(text)
        counts={label:sum(bool(re.search(pattern,line)) for line in text.splitlines())
            for label,pattern in {"driver":"laser_la_txn_run$", "entry":"laser_la_txn_"+name+"$","leaf":"laser_la_(?:leaf_|measure_leaf|simple_tree_measured_leaf|txn_leaf_storage)",
             "unrelated":"laser_la_(?:resolve_comparison|lengths_text_refusal|line_record|line_glyph)"}.items()}
        print(name,counts)
        symbols[name]=counts
    compared=compare(bins,{name:out/name for name in symbols})
    for name,c in symbols.items():
        assert c["entry"] and c["driver"] and not c["unrelated"] and (c["leaf"]>0)==(name!="no_leaf"),symbols
    return dict(commands=commands+[f"clang -O3 -ffp-contract=off product.c {' '.join(p.name for p in objects)} {strip} -lm","nm --defined-only on three products"],symbols=symbols,paired_outputs=compared)

def compare(*groups,env=None):
    for name,argc,x,y,*more in cases():
        args=["x"]*(int(argc)-1)
        expected=f"{x} × {y} px\n"
        if more: expected=f"Ok([LayoutUnit({more[0]}), LayoutUnit({more[1]})])\n"+expected
        for group in groups:
            path=group[name]
            assert run(path,*args,capture=True,env=env)==expected,(name,argc,path)
    return len(cases())
