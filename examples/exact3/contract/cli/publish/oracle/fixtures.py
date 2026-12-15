"""Re-use the two test bodies and capture each actual compiler input."""
import re
def stage(src, cases):
    reach=(src/'src/reach.rs').read_text()
    private=reach[reach.index('fn catalog('):reach.index('/// Whether the root')]
    pre='use std::path::Path; use serde_json::{Value,json}; use exact_plan::Plan;\n'
    (cases/'reach.rs').write_text(pre+private+(cases/'reach.rs').read_text())
    app=(src/'tests/it/agent_manifest.rs').read_text().split('r#"')[1].split('"#;')[0]
    (cases/'tools.contract').write_text(app)
    launch=(src/'tests/it/launch_identity.rs').read_text()
    launch=launch[launch.index('use super::warnings::warned;'):].replace('use super::warnings::warned;','')
    launch=launch.replace('contract::compile_warned(', 'capture(')
    names=re.findall(r'#\[test\]\s*fn (\w+)',launch)
    assert len(names)==2
    launch=launch.replace('#[test]','')
    launch+="""
fn capture(src:&str)->(Result<exact_plan::Plan,contract::CompileError>, Vec<contract::CompileError>){
    let (result,warnings)=contract::compile_warned(src);
    let rows:Vec<_>=warnings.iter().map(|w|(&w.id,w.span.line,&w.message)).collect();
    println!("{}",serde_json::json!(["launch",src,result.is_ok(),rows]));
    (result,warnings)
}
fn warned(src:&str)->Vec<(String,u32)> {
    let (p,w)=capture(src);
    p.unwrap();
    w.into_iter().map(|v|(v.id,v.span.line)).collect()
}
"""
    launch+='pub fn run(){'+''.join(n+'();' for n in names)+'}\n'
    (cases/'launch.rs').write_text(launch)
    surface=(src/'tests/it/plan_surface.rs').read_text()
    fixture=re.search(r'const SOURCE: &str =\s*(".*?");',surface)[1]
    build=re.search(r'app.write\(\s*"app.contract",\s*(".*?"),',surface)[1]
    args=re.findall(r'(&\[\s*"app.contract".*?\])',surface,re.S|re.M)
    assert len(args)==4, args
    (cases/'plans.rs').write_text('const SOURCE:&str='+fixture+';\nconst BUILD:&str='+build+
        ';\nconst ARGS:&[&[&str]]=&['+','.join(args)+'];\n')
