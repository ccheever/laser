use super::link;
use exact_core_plan::{self as cp,StyleColumn};
use exact_plan::Plan;
use std::path::Path;

fn driver(p:&Plan){
    let (flex,grid)=cp::solvers::<{cp::GUARD_CALLS|cp::DISPLAY_TOGGLE|cp::OPTIONAL_DISPLAY}>(p);
    let buttons=p.nodes.iter().any(|n|cp::button_box(p,&n));
    let cols=cp::flex_columns(p);
    let layout=cp::needs_layout(p);
    let args=[layout,flex,grid,cols,buttons,false];
    println!("{}",serde_json::json!(["layout",args,link::layout_link(p)]));
    if let Ok(src)=link::emit_tier2(p) {
        let mut args=args;
        args[5]=true;
        let selected=src.lines().find_map(|l|l.strip_prefix("    layout: ")).unwrap().strip_suffix(',').unwrap();
        println!("{}",serde_json::json!(["layout",args,selected]));
    }
}
pub fn cases(root:&Path){
    let fixtures=root.join("engine/core-link/tests/fixtures");
    let mut p=contract::compile(&std::fs::read_to_string(fixtures.join("products/panel.contract")).unwrap()).unwrap();
    for n in [3,2,1,0] {
        for (i,r) in p.routes.iter_mut().enumerate() { r.tab=i<n; }
        for accounts in [false,true] {
            let base=link::dynamic(StyleColumn::Web);
            let d=link::development(&p,StyleColumn::Web,accounts);
            let separate=!std::ptr::eq(base.data.unwrap(),d.data.unwrap());
            let tabs=p.routes.iter().map(|r|u8::from(r.tab)).collect::<Vec<_>>();
            println!("{}",serde_json::json!(["dev",base.property_mask,tabs,accounts,d.property_mask,separate,d.theme.is_some()]));
        }
    }
    let mut files=std::fs::read_dir(fixtures.join("products")).unwrap().map(|f|f.unwrap().path()).collect::<Vec<_>>();
    files.sort();
    for file in files {
        if file.extension().unwrap()!="contract" { continue; }
        let plan=contract::compile(&std::fs::read_to_string(file).unwrap()).unwrap();
        driver(&plan);
    }
    for display in ["view","row","column","view display=\"grid\" grid-template-columns=\"120px 1fr\""] {
        for child in ["text \"Hello\"","button \"Go\"","column","row","view display=\"grid\" grid-template-columns=\"1fr\""] {
            let source=format!("component App:\n  view:\n    {display}:\n      {child}\n");
            if let Ok(p)=contract::compile(&source) { driver(&p); }
        }
    }
    for a in ["view", "row", "column", "view display=\"grid\" grid-template-columns=\"1fr\""] {
        for b in ["view","view display=\"grid\" grid-template-columns=\"1fr\""] {
            let source=format!("component App\n  view\n    {a}\n      {b}\n        button width=40 height=32 aria-label=\"Go\"\n");
            let p=contract::compile(&source).unwrap();
            driver(&p);
        }
    }
    let mut empty=contract::compile("component App\n  view\n    text \"Hello\"\n").unwrap();
    empty.nodes.to_mut().clear();
    empty.bindings.to_mut().clear();
    driver(&empty);
}
