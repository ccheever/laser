use super::{hex,words};

pub fn observe(){
    missing();
    use exact_kernel_style::generated::{SYMBOL_ROLES,symbol_role};
    for key in include_str!("roles.txt").lines().chain(["arrow.back.ios","arrow_back_ios","sf/gearshape", "Gearshape","","☀","not-a-role"]){
        let index=symbol_role(key).map_or(u32::MAX,|v|u32::try_from(SYMBOL_ROLES.iter().position(|&k| k==v).unwrap()).unwrap());
        println!("role\t{}\t{index}",hex(key.as_bytes()));
    }
    for target in ["ios","macos","watchos","tvos","web","linux","android","windows","IOS",""]{
        for sf in [false,true]{
            for svg in 0..3{
                let icon=forma::Icon{name:"icon.a".into(),material:None,sf:sf.then(||"SF".into()),svg:None,line:0,col:0,written:0};
                let image=(svg!=0).then(||crate::icon_svg::Svg{view_box:String::new(),path:String::new(),even_odd:false,fix:String::new(),not_template:(svg==2).then(String::new)});
                let value=match drawn(target,&icon,image.as_ref()){Some("sf")=>1,Some("svg")=>2,_=>0};
                println!("draw\t{}\t{}\t{}\t{}\t{}",hex(target.as_bytes()),sf,svg,value,hex(without(target).unwrap_or_default().as_bytes()));
            }
        }
    }
    for s in [r#"{}"#,r#"null"#,r#"[]"#,r#"{"host":{"linux":true,"ios":null},"deploy":{"store":{"ios":{},"web":{}},"binaries":{"linux":true}}}"#,
        r#"{"host":{"x":true},"host":{"\u0061":1,"web":1,"":1,"z":null}}"#,
        r#"{"host":["a"],"deploy":{"store":{"a":true},"store":false,"binaries":{"web":1}}}"#,
        r#"{"deploy":{"store":{"a":true}},"deploy":{"binaries":{"b":true}}}"#,
        r#"{"host":{"é":false,"android":true,"web":{"nested":false},"linux":2}}"#]{
        let app=serde_json::from_str(s).unwrap();
        let mut text=String::new();
        let mut ends=vec![];
        for t in targets(None,Some(&app)){
            text.push_str(&t.described());
            ends.push(u32::try_from(text.len()).expect("asset offset exceeds u32"));
        }
        println!("targets\t{}\t{}\t{}",hex(s.as_bytes()),hex(text.as_bytes()),words(&ends));
    }
    for (sf,view,path,svg) in [("","","",""),("bubble","0 0 10 10","evenodd:M1;M2","icons/é.svg")]{
        let r=Resolved{name:"i".into(),sf:sf.into(),view_box:view.into(),path:path.into(),svg:svg.into()};
        println!("form\t{}\t{}\t{}\t{}\t{}",hex(sf.as_bytes()),hex(view.as_bytes()),hex(path.as_bytes()),hex(svg.as_bytes()),hex(r.form().as_bytes()));
    }
}
fn missing(){
    for target in ["android","linux","windows","ios","web","watchos"]{
        for sf in ["","gearshape","other"]{
            let mut cx=LowerCx::default();
            cx.targets.push(Target{name:target.into(),from:vec![]});
            let icon=forma::Icon{name:"icon.a.b".into(),material:None,sf:(!sf.is_empty()).then(||sf.into()),svg:None,line:1,col:2,written:1};
            let errors=declare(&mut cx,&[icon],&|_|Home{root:None,package:None},&|_,_|Span::default(),&|_|false);
            let role=crate::symbols::role_by_apple_name(sf).unwrap_or("");
            let other=non_apple_targets(&cx).first().map(|t|t.name.clone()).unwrap_or_default();
            let msg=errors.first().map_or("",|e|&*e.message);
            println!("missing_case\t{}\t{}\t{}\t{}\t{}",hex(target.as_bytes()),hex(sf.as_bytes()),hex(role.as_bytes()),hex(other.as_bytes()),hex(msg.as_bytes()));
        }
    }
}
