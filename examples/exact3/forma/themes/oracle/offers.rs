fn offer_rows(){
    use import::{Mapped,Offer};
    let at=|v:&str|At{value:v.to_owned(),line:1,col:1};
    let token=|name:&str,value:&str,axis:Option<&str>|Token{
        name:at(name),value:at(value),kind:None,meta:vec![],
        whens:axis.into_iter().map(|key|syntax::When{
            conds:vec![(key.into(),"a".into())],value:at("red"),line:2,col:1
        }).collect()
    };
    let mut v=Vocab::default();
    for name in ["background","label","secondary-background","separator","AccentColor","Badge"]{
        v.roles.push(Role{name:name.into(),system:matches!(name,"AccentColor"|"Badge"),fallback:["".into(),"".into()],accent:false})
    }
    let roles=v.roles.iter().map(|r|(r.name.clone(),r.system)).collect::<Vec<_>>();
    for prefix in ["a",""]{
        let name=|key:&str|import::forma_name(prefix,&[key]);
        for stage in 0..12{
            let mut d=Design::default();
            let mut proposals=vec![];
            for key in ["surface.body","accent","background","foreground","primary","card","border","support"]{
                let whens=if stage==4 || (stage==5 && key=="support"){vec![(vec![("theme".into(),"a".into())],"red".into())]}else{vec![]};
                let kind=(stage==7).then_some("length");
                proposals.push(Mapped{name:name(key),value:if stage==5{name("support")}else{"red".into()},kind,whens})
            }
            if stage==0{proposals.clear()}
            if stage>1{
                let axis=match stage{3=>Some("theme"),4|8=>Some("brand"),_=>None};
                d.tokens.push(token("AccentColor",if stage==6{"dial"}else{"blue"},axis));
                d.tokens.push(token("-exact-Label",&name("foreground"),axis));
                d.tokens.push(token("-exact-background",&name("surface.body"),axis));
                d.tokens.push(token("Badge",&format!("mix({},red,1)",name("primary")),Some("theme")));
                d.tokens.push(token("-exact-separator","a",None));
                d.tokens.push(token(&name("primary"),"white",axis));
                d.tokens.push(token(&name("accent"),"white",axis));
                d.tokens.push(token(&name("surface.body"),"white",axis));
                d.tokens.push(token(&name("background"),"white",axis));
                if stage==10{
                    d.tokens.push(token("dep","blue",Some("theme")));
                    proposals[4].value="dep".into();
                }
                if stage==6{d.dials.push(syntax::Dial{name:at("dial"),kind:syntax::DialKind::Color,value:at("#abc"),range:None,meta:vec![]})}
                if stage==9{d.tokens[0].value=at(&format!(" {} ",name("accent")))}
            }
            let axes=vec![("theme".to_string(),vec!["default".into(),"a".into()])];
            for shad in [false,true]{
                let axes=if shad && stage!=11{axes.as_slice()}else{&[]};
                let os:Vec<Offer>=if shad{import::shadcn::offers(prefix,&d,&v,axes,&proposals)}
                    else{import::astryx::offers(prefix,&d,&v,&proposals)};
                let mut want=vec![];
                for o in os{
                    string(&mut want,&o.role);string(&mut want,&o.token);string(&mut want,o.note.as_deref().unwrap_or(""));
                    u(&mut want,o.ops.len() as u32);
                    for op in o.ops{
                        let index=|name:&str|d.tokens.iter().position(|t|t.name.value==name).unwrap();
                        match op{
                            edit::Op::AddToken{name,value,..}=>{assert_eq!(name,o.role);assert_eq!(value,o.token);u(&mut want,0)}
                            edit::Op::SetToken{name,value,..}=>{assert_eq!(value,o.token);u(&mut want,1);u(&mut want,index(&name) as u32)}
                            edit::Op::UnsetTokenWhen{name,when}=>{
                                let i=index(&name);u(&mut want,2);u(&mut want,i as u32);
                                u(&mut want,d.tokens[i].whens.iter().position(|w|w.conds==when).unwrap() as u32)
                            }
                            _=>unreachable!()
                        }
                    }
                }
                let mut x=vec![];string(&mut x,prefix);x.extend(xwire::roles(&roles));
                row(if shad{15}else{14},&xwire::packet(&d,&v,&proposals,axes,&[],&[]),&x,&want)
            }
        }
    }
}
