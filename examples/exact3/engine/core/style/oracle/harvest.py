from join import sources
dependencies = ["vendor/base/"+f for f in ("text","fields","radix","ascii","number")] + sources("fonts") + ["storage/wire"]
required = ["core_style_validate_operand","core_style_length","core_sir_validate"]
focus_keys = {"admission":["matrix","units"]}
native_cases = []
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
native_cases.append("record_budget")
focus_keys["wire"]=["rules","malformed","programs"]
focus_keys["encode"]=["rules","record_budget"]
focus_keys["program"]=["record_budget"]
native_cases.extend(["ordered","sort_budget"])
focus_keys["sort"]=["ordered","sort_budget"]
focus_keys["program"]+=["ordered","sort_budget"]
native_cases.append("abi")
focus_keys["bridge"]=["abi"]
required+=["core_style_translate","core_style_binary"]
native_cases.extend(["tokens","paths","chains","token_budget"])
focus_keys["tokens"]=["paths","token_budget"]
required.append("core_style_tokens_export")
native_cases.append("token_bridge")
focus_keys["tokens"].append("token_bridge")
focus_keys["border"]=["grid","sides"]
focus_keys["admitted"]=["admitted_rows"]
required+=["core_style_grid_resolve","core_style_painted_width","core_style_side"]
native_cases+=["selectors","inline","edit_budget"]
focus_keys["selector"]=["selectors","inline","edit_budget"]
native_cases+=["computed","sample_styles"]
focus_keys["cascade"]=["sample_styles"]
focus_keys["computed"]=["sample_styles"]
native_cases.append("draft")
focus_keys["draft"]=["draft"]
focus_keys["cascade"].append("draft")
required.remove("core_style_tokens_export")
required.append("core_style_compute")
