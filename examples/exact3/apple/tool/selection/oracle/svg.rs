fn svg_record(p:&Plan) {
    let v=views::project(p);
    let regions:Vec<_>=p.regions.iter().map(|r|r.parent.map_or(u32::MAX,|id|id.0)).collect();
    println!("{}",json!({"svg_roots":svg_roots(p),"nodes":hex(&v.nodes),
        "bindings":hex(&v.bindings),"derives":v.derives,"code":hex(&p.code),
        "spans":hex(&v.spans),"text":hex(&v.text),"theme":views::theme_rows(p),
        "regions":regions}));
}

fn svg_cases(){
    use exact_plan::{Code,NodesId};
    for source in [
        "component App\n  view\n    column\n",
        "component App\n  state d = \"M0 0L4 4\"\n  view\n    svg width=24 height=24\n      path d=d\n",
        "component App\n  state on = false\n  view\n    svg width=24 height=24 viewBox=\"0 0 24 24\" color=(on ? \"red\" : \"blue\")\n      rect width=4 height=4 fill=(on ? \"green\" : \"none\")\n",
        "component App\n  view\n    column\n      svg width=24 height=24\n        path d=\"M0 0 L1 1\"\n      svg width=24 height=24\n        path d=\"M0 0 L1 1\"\n",
        "component App:\n  view:\n    column:\n      svg(width=30, height=30, viewBox=\"0 0 30 30\"):\n        circle(cx=15, cy=15, r=6, fill=\"#FF562A\")\n      text \"end\" text-wrap=\"balance\"\n",
    ] {svg_record(&contract::compile(source).unwrap());}
    let base=contract::compile("component App\n  view\n    svg width=24 height=24\n      path d=\"M0 0 L1 1\" stroke=\"red\"\n").unwrap();
    let root=base.nodes.iter().position(|n|n.node_type==7).unwrap();
    let child=base.nodes.iter().position(|n|n.node_type==15).unwrap();
    let sample=|target:usize,node:u8,changes:&[(bool,u16,&str)]|{
        let mut p=base.clone();
        p.nodes.to_mut()[child].node_type=node;
        let mut row=p.bindings.get(0).unwrap();
        let start=p.bindings.len() as u32;
        for &(style,id,value) in changes {
            row.id=id;
            row.kind=if style {BindingKind::Style} else {BindingKind::Prop};
            let offset=p.code.len() as u32;
            if let Some(num)=value.strip_prefix("number:") {
                p.code.to_mut().push(0);
                p.code.to_mut().extend(num.parse::<f64>().unwrap().to_le_bytes());
            } else if value=="bool" {
                p.code.to_mut().extend([1,1]);
            } else {
                let index=p.strings.len() as u32;
                p.strings.push(value);
                p.code.to_mut().push(2);
                p.code.to_mut().extend(index.to_le_bytes());
            }
            p.code.to_mut().push(40);
            row.expr=Code{offset,len:p.code.len() as u32-offset};
            p.bindings.to_mut().push(row);
        }
        let selected=&mut p.nodes.to_mut()[target];
        selected.bindings.start=start;
        selected.bindings.len=changes.len() as u32;
        for (token,colour) in [("inkBrand","#af1243"),("inkWide","color(display-p3 0 1 0)"),
                               ("inkTwin","light-dark(red, blue)"),("inkBrand","bad")] {
            if !changes.iter().any(|&(_,_,v)|v==token){continue}
            use exact_plan::{StrId,ThemeRow,ThemeSlicesRange};
            let n=p.strings.len() as u32;
            for word in [token,colour,""] {p.strings.push(word);}
            p.theme.push(ThemeRow{name:StrId(n),value:StrId(n+1),role:StrId(n+2),kind:0,
                slices:ThemeSlicesRange{start:0,len:0}});
        }
        svg_record(&p);
    };
    for id in [3,11,31,122,123,124,125,129,130,131,132,0,307,65000] {
        for site in [root,child] {
            sample(site,15,&[(false,id,"other")]);
            sample(site,15,&[(false,id,"number:1")]);
        }
    }
    for (id,value) in [(122,"0 0 20 20"),(122,"0 0 -1 2"),(123,"xMidYMid meet"),(123,"none"),(123,"xMaxYMin slice")] {
        sample(root,15,&[(false,id,value)]);
    }
    for id in [0,1,33,34,48,75,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,255,65000] {
        for site in [root,child] {
            for word in ["number:1","bad"] {sample(site,15,&[(true,id,word)]);}
        }
    }
    for (id,value) in [(97,"red"),(98,"none"),(97,"#ff0"),(75,"blue"),(98,"currentColor"),
        (98,"rgb(1,2,3)"),(97,"light-dark(red, blue)"),(97,"url(#grad)"),(98,"CanvasText"),
        (99,"0px"),(100,"butt"),(100,"round"),(100,"square"),(101,"miter"),(101,"bevel"),(101,"round"),
        (102,"0"),(102,"1"),(103,"2 3 5"),(103,"none"),(103,"-2"),(103,"0,0"),(104,"-2px"),
        (107,"evenodd"),(107,"nonzero"),(116,"rotate(90)"),(116,"translate(1 2) scale(2)") ]{
        sample(child,15,&[(false,125,"M0 0 L1 1"),(true,id,value)]);
    }
    for value in ["hidden","clip","visible"] {sample(root,15,&[(true,33,value),(true,34,value)]);}
    for node in [1,7,14,15,16,17,18,19,20,21,22,31,255] {
        sample(child,node,&[]);
        sample(child,node,&[(false,124,"0 0 1 1 20 20"),(true,110,"5"),(true,0,"3px"),(true,1,"8"),(true,114,"2")]);
    }
    for value in ["","  "," none ","M0 0L1 1","M0 0 C1 5 4 2 1 1Z","M0 0 X","M", "M5 5A2 3 0 0 1 7 8", "M0 0 L99999 0"] {
        sample(child,15,&[(false,125,value)]);
        sample(child,15,&[(false,125,value),(true,98,"red"),(true,103,"2 3")]);
    }
    for value in ["number:2","0.01","2 4","0 0","-1 2"] {
        sample(root,15,&[(true,98,"red"),(true,103,value)]);
        sample(child,15,&[(false,125,"M0 0 L5000 0"),(true,98,"red"),(true,103,value),(true,99,"0")]);
    }
    for (a,b) in [("red","bad"),("bad","red")] {sample(child,15,&[(true,98,a),(true,98,b)]);}
    for item in ["inkBrand","inkWide","inkTwin","unknownToken"] {
        for id in [75,97,98] {
            sample(child,15,&[(false,125,"M0 0 L2 4"),(true,id,item)]);
        }
    }
    let long=format!("M0 0{}"," L3 7 L8 2".repeat(61));
    sample(child,15,&[(false,125,&long)]);
    sample(child,15,&[(false,125,&format!("{long}X"))]);
    for value in ["none","rotate(45)","matrix(1 0 0 1 1 1)","translate(2) invalid(1)"] {
        sample(child,15,&[(false,125,"M1 2L3 4"),(true,116,value)]);
    }
    let mut region=contract::compile("component App\n  state on = false\n  view\n    column\n      if on\n        text \"hello\"\n").unwrap();
    if !region.regions.is_empty() {
        region.nodes.to_mut()[0].node_type=7;
        region.regions[0].parent=Some(NodesId(0));
        svg_record(&region);
    }
}
