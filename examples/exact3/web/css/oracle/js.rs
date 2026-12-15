#[derive(Clone,Copy)]
struct NodesId(u32);
struct Plan {strings:Vec<String>,hoist:u32}
struct Census {css_sheet:Sheet,css_sheet_used:Option<BTreeSet<usize>>,development:bool,pointer:()}
mod census {pub(super) use super::Census;}
fn can_hoist_site(plan:&Plan,_:usize,_:&str,_:&())->bool {plan.hoist==1}
fn can_hoist_prefix(plan:&Plan,_:usize,_:&str,_:&())->bool {plan.hoist==2}
fn dynamic_style_ids(_:&Plan,_:usize,_:&str,_:&())->BTreeSet<StyleId>{BTreeSet::new()}
fn can_share_class(_:&Plan,_:NodesId,census:&Census)->bool{census.css_sheet.enabled}

fn attributes(){
    for (parts,prefix,live) in [
        (vec![],0,vec![]),
        (vec!["\"\""],0,vec![]),
        (vec!["\"display:flex;\"","\"height:2;\"","\"width:1;\""],1,vec![]),
        (vec!["\"row-gap:3;\"","\"column-gap:3;\""],0,vec!["x","\"a\"","\"b\""]),
        (vec!["\"padding-left:0;\"","\"padding-top:0;\"","\"padding-right:0;\"","\"padding-bottom:0;\""],0,vec!["\"height:1;\"","x"]),
        (vec!["\"<\"","dynamic","\"a\"","\"b\""],1,vec!["\"d\"","\"e\""]),
        (vec!["\"not-css\""],0,vec!["\"\""]),
        (vec!["\"\"","bad"],2,vec!["v"]),
        (vec!["\"revert-layer:1;\""],0,vec!["v"]),
        (vec!["\"color:red;\""],0,vec!["\"blue\"","\"yellow\""]),
    ]{
        for (hoist,development,link) in [(0,false,false),(1,false,false),(2,false,false),(1,true,false),(2,false,true)]{
            let mut c=Census{css_sheet:Sheet::default(),css_sheet_used:None,development,pointer:()};
            c.css_sheet.enabled=true;
            let plan=Plan{strings:vec![],hoist};
            let mut attrs=vec![];
            let strings=|v:&Vec<&str>| v.iter().map(|s|s.to_string()).collect();
            Sheet::emit_js_style_attrs(&plan,0,"div",&mut c,strings(&parts),prefix,strings(&live),link,&mut attrs);
            row(json!(["js",parts,prefix,live,hoist,development,link,attrs.concat(),c.css_sheet.snapshot_uses()]));
        }
    }
}
