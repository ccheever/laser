fn draw_record(p:&Plan, resident:bool, roster:std::result::Result<Vec<(&str,usize)>,&str>) {
    let v=views::project(p);
    let surfaces:Vec<_>=p.surfaces.iter().flat_map(|s| [s.name.0,s.args.len]).collect();
    let mut names=Vec::new();
    let mut pairs=Vec::new();
    let complete=match &roster {
        Ok(list)=>{
            for (name,n) in list {
                let start=names.len();
                names.extend_from_slice(name.as_bytes());
                pairs.extend([start,names.len(),*n]);
            }
            1
        },
        Err(text)=>{names.extend_from_slice(text.as_bytes());2}
    };
    let mut warnings=Vec::new();
    let mut asked=false;
    let result=draw_answer(p,resident,roster,&mut asked,&mut warnings).unwrap();
    let selected:Vec<_>=result.drawers.iter().map(|name|
        p.surfaces.iter().find(|s|p.str(s.name)==name.as_str()).unwrap().name.0).collect();
    let mut item=json!({"draw_answer":selected,"resident":resident,"surfaces":surfaces,
        "nodes":hex(&v.nodes),"bindings":hex(&v.bindings),"derives":v.derives,"code":hex(&p.code),
        "spans":hex(&v.spans),"text":hex(&v.text),"names":hex(&names),"pairs":pairs,"complete":complete,
        "asked":asked,"undrawn":result.has_undrawn,"refusals":result.refusals,
        "single":result.single_refusal,"warnings":warnings});
    item["published"]=json!(at_draw_publish(result).map_err(|e|e.to_string()));
    println!("{item}");
}

fn draw_cases() {
    let [bad,dynamic,good]=include!("at_canvas.in");
    for p in [&bad,&dynamic,&good] {
        for resident in [false,true] {
            draw_record(p,resident,Err("no data/Cargo.toml crate in app directory"));
            draw_record(p,resident,Ok(vec![]));
            draw_record(p,resident,Ok(vec![("rectangle",1)]));
            draw_record(p,resident,Ok(vec![("rectangle",2),("rectangle",usize::MAX)]));
        }
    }
    // Place the colour refusal after a separate non-canvas site. Vary
    // whether the bad site is selected, missing, or hidden by a failure.
    for src in [&bad,&dynamic] {
        let mut pair=src.clone();
        let canvas=pair.nodes.get(0).unwrap();
        let mut first=canvas;
        first.node_type=exact_schema::NodeType::Text as u8;
        first.bindings.len=0;
        let mut alt=canvas;
        alt.bindings.len=0;
        let mut surface=pair.surfaces[0].clone();
        surface.name=exact_plan::StrId(pair.strings.len() as u32);
        pair.strings.push("other");
        alt.surface=Some(exact_plan::SurfacesId(pair.surfaces.len() as u32));
        pair.surfaces.push(surface);
        for n in [1usize,31] {
            let mut sites=vec![first;n];
            sites.extend([canvas,alt]);
            *pair.nodes.to_mut()=sites;
            for resident in [false,true] {
                draw_record(&pair,resident,Err("target cancelled"));
                draw_record(&pair,resident,Ok(vec![("rectangle",1)]));
                draw_record(&pair,resident,Ok(vec![("other",1)]));
                draw_record(&pair,resident,Ok(vec![("rectangle",1),("other",1)]));
                draw_record(&pair,resident,Ok(vec![]));
            }
        }
    }
    let mut p=good;
    let node=p.nodes.get(0).unwrap();
    let mut other=node;
    other.node_type=exact_schema::NodeType::Text as u8;
    other.bindings.len=0;
    let mut blank=node;
    blank.surface=None;
    let mut named=Vec::new();
    let words=["zeta","a","a\u{301}","t\n\"\\\t\0","Été","🍒",""];
    for (i,name) in words.into_iter().enumerate() {
        let mut surface=p.surfaces[0].clone();
        surface.name=exact_plan::StrId(p.strings.len() as u32);
        p.strings.push(name);
        surface.args.len=i as u32;
        let mut x=node;
        x.surface=Some(exact_plan::SurfacesId(p.surfaces.len() as u32));
        p.surfaces.push(surface);
        named.push(x);
    }
    let b=p.bindings.get(0).unwrap();
    for id in [61,62,63,142,143,144] {
        for kind in [BindingKind::Prop,BindingKind::Style] {
            p.bindings.to_mut().push(exact_plan::BindingsRow{id,kind,..b});
        }
    }
    other.bindings.start=(p.bindings.len()-12) as u32;
    other.bindings.len=12;
    // A property with the same numeric ID must not behave as a style.
    for k in [2u32,3,8,9] {
        let mut item=other;
        item.bindings.start+=k;
        item.bindings.len=1;
        *p.nodes.to_mut()=vec![node,item];
        draw_record(&p,false,Ok(vec![("rectangle",1)]));
    }
    for nodes in [vec![],vec![other],vec![blank],vec![other,blank,blank],
            vec![named[0],named[1],named[0],node,other,named[4]],
            vec![blank,named[1],other,blank,named[2]],
            vec![named[5],named[2],named[6],named[3],named[0],named[2],named[4],named[1],node,other]] {
        *p.nodes.to_mut()=nodes;
        for resident in [false,true] {
            draw_record(&p,resident,Err("worker failed\nnext line"));
            draw_record(&p,resident,Ok(vec![]));
            draw_record(&p,resident,Ok(vec![("a",1),("extra",3),("a",2),("zeta",0)]));
            draw_record(&p,resident,Ok(vec![("a",2),("rectangle",1),("a",1),("",6),("🍒",5)]));
            draw_record(&p,resident,Ok(words.into_iter().enumerate().map(|(i,s)|(s,i)).chain([("rectangle",1)]).collect()));
        }
    }
}
