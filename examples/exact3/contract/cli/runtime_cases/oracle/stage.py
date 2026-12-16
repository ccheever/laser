from pathlib import Path
import re,shutil

def stage(work,cli):
    tests=cli/"tests"
    from adapter.install import write_store
    write_store(work)
    shutil.copy("oracle/capture.rs",work)
    for folder in ("support","calls"):
        path=work/folder
        if path.is_symlink(): path.unlink()
        path.mkdir(exist_ok=True)
    runner(tests,work)
    kernel=(tests/"support/test_kernel.rs").read_text()
    old="        self.tree.find_by_test_id(test_id)"
    assert kernel.count(old)==1
    kernel=kernel.replace(old,Path("oracle/lookup.rs").read_text())
    (work/"support/test_kernel.rs").write_text(kernel)
    with (work/"capture.rs").open('a') as f:
        f.write(Path("oracle/sample.rs").read_text())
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

def runner(tests,work):
    source=(tests/'support/core_runner.rs').read_text()
    start=source.index('        let res = self.engine.act_by_name')
    source=source[:start]+'''        let names: Vec<_> = self.plan().actions.iter().map(|a| self.plan().str(a.name)).collect();
        let which = names.iter().position(|s| *s == name);
        crate::record(serde_json::json!(["act",names,name,which,format!("{params:?}")]));
'''+source[start:]
    start=source.index('        if res.is_err()',source.index('    fn dispatch_event('))
    source=source[:start]+'''        let pairs:Vec<_>=self.kernel.tree().preorder_nodes().into_iter()
            .flat_map(|n|[self.snapshot.map_back(n.id),n.id,0,0]).collect();
        crate::record(serde_json::json!(["dispatch",view,node,kind.name(),format!("{payload:?}"),res.as_ref().err(),pairs]));
'''+source[start:]
    start=source.index('        self.engine\n',source.index('pub fn take_commands'))
    end=source.index('\n    }',start)
    source=source[:start]+'''        let result: Vec<Command> = '''+source[start:end].strip()+''';
        crate::record(serde_json::json!(["drain",result.iter().map(|c| (&c.name,format!("{:?}",c.args))).collect::<Vec<_>>()]));
        result'''+source[end:]
    start=source.index('        self.viewport.width = width;')
    source=source[:start]+'''        crate::record(serde_json::json!(["viewport",width,height,self.root_font_size,crate::capture::sample(width as f32,height as f32,self.root_font_size)]));
'''+source[start:]
    start=source.index('        let mut engine = from_plan_viewport')
    source=source[:start]+'''        crate::record(serde_json::json!(["boot",url,vp.width,vp.height,vp.font,plan.actions.len(),crate::capture::sample(vp.width,vp.height,vp.font)]));
'''+source[start:]
    for field in ('slot','derive'):
        old=f'        self.engine.{field}_by_name(name)'
        assert old in source
        source=source.replace(old,'''        let value='''+old.strip()+''';
        let rows: Vec<_> = self.plan().FIELDs.iter()
            .map(|r| (r.owner.is_some(), self.plan().str(r.name))).collect();
        let pos = rows.iter().position(|(owned,s)| !owned && *s == name);
        crate::record(serde_json::json!(["FIELD",name,format!("{value:?}"),rows,pos]));
        value'''.replace('FIELD',field))
    (work/'support/core_runner.rs').write_text(source)
