from pathlib import Path
import re,shutil

def stage(work,cli):
    tests=cli/"tests"
    shutil.copy("../projection/oracle/adapter/store.rs",work)
    shutil.copy("oracle/capture.rs",work)
    for folder in ("support","calls"):
        path=work/folder
        if path.is_symlink(): path.unlink()
        path.mkdir(exist_ok=True)
    shutil.copy(tests/"support/core_runner.rs",work/"support")
    kernel=(tests/"support/test_kernel.rs").read_text()
    old="        self.tree.find_by_test_id(test_id)"
    assert kernel.count(old)==1
    kernel=kernel.replace(old,Path("oracle/lookup.rs").read_text())
    (work/"support/test_kernel.rs").write_text(kernel)
    names=[]
    for path in ("behavior.rs","it/calls.rs","it/calls/values.rs","it/fns.rs","it/function_graph.rs",
                 "behavior/conditional_attribute_selection.rs","behavior/duo_lab.rs"):
        src=(tests/path).read_text()
        dest=path.split("/",1)[-1]
        if path=="behavior.rs":
            src="use crate::exact_runner;\n"+src[src.index("#[test]"):]
            src=src.replace("    assert_eq!",Path("oracle/scene.rs").read_text()+"    assert_eq!")
        src=re.sub(r'include_str!\(\s*"([^"]+)"\s*\)',lambda m:'include_str!("'+str((tests/path).parent/m[1])+'")',src)
        for original, fn in [("compile","compile"),("compile_path","path"),("compile_path_all","all"),
                             ("compile_path_mapped","mapped"),("testing::compile_snapshot","snapshot"),
                             ("SourceMap::compile_path_capturing","selection"),("tests","tests")]:
            src=src.replace("contract::"+original+"(","crate::capture::"+fn+"(")
        for fn in ["lean","lean_plain","lean_components"]:
            src=re.sub("contract::lean::"+fn+r"\b","crate::capture::"+fn,src)
        for arg in ["&bytes","&plan.encode()"]:
            src=src.replace(f'map.selection_table({arg}, ',f'crate::capture::table(&map,{arg}, ')
        src=re.sub(r'(crate::capture::table\(.*\))\.unwrap\(\);',r'\1;',src)
        names.extend(dest[:-3].replace("/", "::")+"::"+n for n in re.findall(r"#\[test\]\s+fn (\w+)\(",src))
        (work/dest).write_text(src)
    with (work/"capture.rs").open("a") as f:
        for name in ("lean","lean_plain","lean_components"):
            f.write(f"""
pub fn {name}(src:&str,name:&str)->Result<String,CompileError>{{
    let a=contract::lean::{name}(src,name);
    record(json!(["{name}",src,name,a.as_ref().unwrap()]));
    a
}}
""")
    return names
