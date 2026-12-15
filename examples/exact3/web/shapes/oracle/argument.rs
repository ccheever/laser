#[test]
fn shapes_extra_factory_args() {
    for name in ["", "@prop", "v", "é", "-->", "x-->\u{2029}\0😀", "-<\\\""] {
        let quoted=crate::resource::quote(name);
        for (split,_) in name.char_indices().chain(std::iter::once((name.len(),' '))) {
            let prefix=crate::resource::quote(&name[..split]);
            crate::observe::record(65,&[],&[&name[..split],&name[split..]],&quoted[prefix.len()-1..quoted.len()-1]);
        }
    }
    for name in ["", "@p", "name", "μ", "x\n\"\u{2028}-->\u{0000}<"] {
        for numeric in [false,true]{
            for arithmetic in [false,true] {
                let mut queried=false;
                let mut finite=false;
                let mut val=String::from("p0");
                // ORIGINAL
                let out=format!("{}{val}",if finite{'F'}else{'V'});
                let fields=[name,"p0"];
                crate::observe::record(26,&[numeric as u32,0,0],&fields,if queried{"Q"}else{&out});
                if queried{crate::observe::record(26,&[numeric as u32,1,arithmetic as u32],&fields,&out);}
            }
        }
    }
    for (id,index,ci) in [(0,0,0),(9,10,11),(12345,12,345)]{
        let site=format!("use_action:{id}:{index}");
        for (tag,name) in [(0,format!("use:{id}:{index}")),(1,site.clone()),(2,format!("{site}:c{ci}"))]{
            crate::observe::record(27,&[tag,id,index,ci],&[],&name);
        }
    }
}
