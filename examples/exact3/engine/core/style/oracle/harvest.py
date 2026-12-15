from join import sources
dependencies = ["vendor/base/"+f for f in ("text","fields","radix","ascii","number")] + sources("fonts") + ["storage/wire"]
required = ["core_style_validate_operand","core_style_length","core_sir_validate"]
focus_keys = {"admission":["matrix","units"]}
def prepare(rust, group, generated, run):
    from pathlib import Path
    import shutil
    base=rust/"engine/core"
    compute=(base/"src/style_ir/compute.rs").read_text()
    Path("grid.rs").write_text(compute[compute.index("#[derive(Clone, Copy, Debug)]"):compute.index("impl StyleSite {")])
    shutil.copyfile(base/"src/style_ir/tokens.rs","private_tokens.rs")
    src=(base/"src/style_ir.rs").read_text()
    # Private probes are appended in a fresh copy. The test binary
    # sees the same source and the pinned Cargo build script output.
    shutil.copytree(base/"src","probe")
    shutil.copyfile(group/"oracle/private.rs","probe/style_ir/private.rs")
    shutil.copyfile(group/"oracle/computed.rs","probe/style_ir/computed.rs")
    shutil.copyfile(group/"oracle/values.rs","probe/style_ir/k_values.rs")
    with Path("probe/layout_seam.rs").open("a") as f:
        f.write("\npub(crate) fn sample(s: &crate::CoreSession)->Option<&insets::Insets>{s.layout.insets.as_deref()}\n")
    with Path("probe/style_ir.rs").open("a") as f:
        f.write("\npub mod private; mod computed; mod k_values;\n")
    with Path("probe/lib.rs").open("a") as f:
        f.write("\nextern crate std; fn main(){ style_ir::private::collect(); }\n")
    run("env","OUT_DIR="+str(generated),"rustc","--edition","2021","-Cpanic=abort","-Cdebug-assertions=no","probe/lib.rs","-o","probe-style")
    run("./probe-style")
    def exact(sig):
        a=src.index(sig)
        return src[a:src.index("\n    }",a)+6]
    Path("parent.rs").write_text("impl ComputedStyle {"+exact("fn custom_tokens(")+exact("pub fn token(")+"}\n"+exact("fn copy_slice<").split("\n}")[0]+"\n}")
    test=(base/"tests/shipped_ir.rs").read_text()
    start=test.index("fn custom_property_chains_match_a_plain_cascade")
    draw=test[test.index("    for seed in ",start):]
    gen=draw[:draw.index("        let mut s = CoreSession")]
    gen+=draw[draw.index("        child.extend("):draw.index("        let inherited:")]
    Path("draw.rs").write_text("{const NAMES:u16=8;"+gen+"""
        let p=run(parent,None,&mut data);
        let _=run(child,Some(&p),&mut data);
        if seed==8 {std::fs::write("paths.bin",&data).unwrap();}
    }}""")

native_cases = ["record_budget", "ordered", "sort_budget", "abi",
                "tokens", "paths", "chains", "token_budget", "token_bridge",
                "selectors", "inline", "edit_budget", "computed", "sample_styles",
                "draft", "subscribed"]
focus_keys.update({
    "wire":["rules","malformed","programs"],
    "encode":["rules","record_budget"],
    "program":["record_budget","ordered","sort_budget"],
    "sort":["ordered","sort_budget"],
    "bridge":["abi"],
    "tokens":["paths","token_budget","token_bridge"],
    "border":["grid","sides","boundary"],
    "admitted":["admitted_rows","boundary"],
    "selector":["selectors","inline","edit_budget"],
    "cascade":["sample_styles","draft"],
    "computed":["sample_styles"],
    "views":["sample_styles"],
    "draft":["draft"],
})
required+=["core_style_translate","core_style_binary","core_style_grid_resolve",
           "core_style_painted_width","core_style_side","core_style_compute"]

def generated(lib, run):
    import json
    run("clang","-std=c11","-O3","-ffp-contract=off","-c","native/unit.c","-o","style.o")
    run("rustc","--edition","2021","-O","-Cpanic=abort","--extern","exact_core="+lib,
        "-Clink-arg=style.o","generated.rs")
    counts=json.loads(run("./generated"))
    assert counts["inputs_per_entry"]>=1000000
    return counts

dependents=["exact-core-layout"]
required+=["core_resolve_tokens","core_token_walk"]
required_calls=[("exact-core-layout","core_style_admitted"),("exact-core-plan","core_style_compute")]
native_cases.append("sandbox_edges")
focus_keys["wire"].append("writer_edges")
focus_keys["encode"].append("writer_edges")
focus_keys["program"].append("sandbox_edges")
native_cases.append("workspace")
focus_keys["sort"].append("workspace")
native_cases.append("abi_errors")
focus_keys["bridge"].append("abi_errors")
