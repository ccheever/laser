"""Link the core Rust adapter to the lead's graph, with sibling providers."""
from pathlib import Path
import os, sys, shutil, re

def install(it):
    work,tree,tool=it.work,it.tree,it.tree/it.tool
    root=Path.cwd().parent
    sys.path.insert(0,str(root/"oracle"))
    os.environ["AT_WORK"]=str(work)
    from linked import install_selection
    examples=tool/"examples"
    examples.mkdir(exist_ok=True)
    shutil.copyfile(root/"vendor/engine/core_plan/bytecode/oracle/adapter/tables.rs",examples/"at_core_tables.in")
    shutil.copyfile(root/"oracle/app_inputs.rs",examples/"at_app_inputs.in")
    try:
        os.chdir(root)
        install_selection(tool)
    finally:
        os.chdir(root/"core")
    p=tool/"src/lib.rs"
    p.write_text(p.read_text()+"\nmod at_bridge;\n")
    # One generated binding and one static archive for all four owners.
    it.instrument("joined/abi/apple_join.rs")
    p=tool/"src/at_bridge.rs"
    code=(root/"oracle/adapter/bridge.rs").read_text()
    p.write_text(code.replace('env!("AT_WORK"), "/abi/apple_tool.rs"', 'env!("CORE_WORK"), "/joined/abi/observed.rs"'))
    p=tool/"src/build/core_product.rs"
    code=p.read_text()
    a=code.index("pub(super) mod k {")
    b=code.index("\n}",a)+2
    p.write_text(code[:a]+"pub(super) use crate::at_bridge as k;"+code[b:])
    p=tool/"build.rs"
    code=p.read_text().replace("native={path}","native={path}/joined").replace("static=coreport","static=at")
    p.write_text(code.replace("/libcoreport.a","/joined/libat.a").replace("/abi/core.rs","/joined/abi/observed.rs"))
    p=tool/"src/build/native_views/local.rs"
    code=p.read_text()
    for method,body in [
        ("local_views","crate::at_bridge::at_packages_local_views(self.bindings.len().try_into().unwrap()).unwrap()"),
        ("can_reuse_host","crate::at_bridge::at_packages_can_reuse(self.providers.len().try_into().unwrap(), self.legacy.len().try_into().unwrap(), self.legacy_root.is_some()).unwrap()")]:
        a=code.index("{",code.index("pub fn "+method+"("))+1
        b=code.index("\n    }",a)
        code=code[:a]+"\n        "+body+code[b:]
    p.write_text(code)
    p=tool/"src/build/catalogue_recipe.rs"
    code=p.read_text()
    a=code.index("{",code.index("pub(super) fn target("))+1
    b=code.index("\n}",a)
    p.write_text(code[:a]+'''
    let mut bytes=[0;32];
    let n=crate::at_bridge::at_catalogue_target(simulator,&mut bytes).unwrap();
    ["aarch64-apple-ios","aarch64-apple-ios-sim"].into_iter()
        .find(|x|x.as_bytes()==&bytes[..n as usize]).unwrap()'''+code[b:])
