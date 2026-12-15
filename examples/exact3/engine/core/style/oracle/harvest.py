from join import sources
dependencies = ["vendor/base/"+f for f in ("text","fields","radix","ascii","number")] + sources("fonts") + ["storage/wire"]
required = ["core_style_validate_operand","core_style_length","core_sir_validate"]
focus_keys = {"admission":["matrix","units"]}
native_cases = []
def prepare(rust, group, generated, run):
    from pathlib import Path
    import shutil
    base=rust/"engine/core"
    shutil.copyfile(base/"src/style_ir/tokens.rs","private_tokens.rs")
    src=(base/"src/style_ir.rs").read_text()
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
