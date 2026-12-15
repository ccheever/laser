fn role_cases(){
    use import::{Mapped,Offer};
    let at=|v:&str|At{value:v.to_owned(),line:1,col:1};
    let token=|name:&str,value:&str,branch:Option<&str>|Token{
        name:at(name),value:at(value),kind:None,meta:vec![],
        whens:branch.into_iter().map(|v|syntax::When{
            conds:vec![("brand".into(),"a".into())],value:at(v),line:2,col:1
        }).collect()
    };
    let mut d=Design::default();
    for key in ["empty","used","size.x","dial_one","dial-two","dial_one"]{
        d.dials.push(syntax::Dial{name:at(key),kind:syntax::DialKind::Number,value:at("1"),range:None,meta:vec![]})
    }
    d.tokens=vec![
        token("Label","mix(a,b, 0.9) used",None),
        token("a","loop + used",Some("size.x")),
        token("loop","a b",None),
        token("b","dial_one",None),
        token("box","-exact-LABEL",None),
        token("Accent","new",Some("change")),
        token("Badge","accent",None),
        token("accent","blue",None),
        token("-exact-Edge","Badge",Some("used")),
        token("Label","blue",None),
        token("relay","æAccent→-exact-label//unknown",None),
        token("one","dial-two",Some("size.x")),
        token("branch","red",Some("Accent")),
    ];
    for t in d.tokens.iter().chain([&token("copy","size.x",None),&token("blank","empty",None)]){
        let (s,i)=xwire::orphan(&d,t);
        let got=import::orphaned_dial(&d,t);
        let expected=got.map_or(0,|v|1+d.dials.iter().position(|t|t.name.value==v).unwrap() as u32);
        row(25,&s,&i.to_le_bytes(),&expected.to_le_bytes())
    }
    let roles=vec![("Label".into(),false),("Accent".into(),true),("Badge".into(),false),("Edge".into(),false)];
    let mapped=|name:&str,v:&str|Mapped{name:name.into(),value:v.into(),kind:None,whens:vec![]};
    let mut changed=mapped("b","new");changed.whens.push((vec![],"not.root".into()));
    let tokens=[changed,mapped("new","-exact-eDGe"),mapped("b","red"),mapped("a","blue"),mapped("Label","b")];
    let mut offers=vec![];
    for (name,change) in [("none",false),("-exact-badge",false),("accent",true),("label",false),("Label",true),("none",true)]{
        let ops=if change{vec![edit::Op::RemoveToken{name:"a".into()}]}else{vec![]};
        offers.push(Offer{role:name.into(),token:"b".into(),ops,note:None});
        for v in [&tokens[..0],&tokens[..1],&tokens[..2]]{
            let mut want=vec![];
            for offer in import::split_roles(&d,&roles,v,&offers){
                let i=d.tokens.iter().position(|t|t.name.value==offer.role&&t.value.value==offer.token).unwrap();
                u(&mut want,i as u32);string(&mut want,offer.note.as_ref().unwrap())
            }
            row(23,&xwire::packet(&d,&Vocab::default(),v,&[],&[],&offers),&xwire::roles(&roles),&want)
        }
    }
    for n in [0,1,2,3,4,5]{
        let v=&tokens[..n];
        for schema in [&roles[..],&[][..]]{
            let mut x=vec![];let r=xwire::roles(schema);
            u(&mut x,r.len() as u32);x.extend(r);
            let calls=std::cell::RefCell::new(vec![]);
            let found=import::reach::names_reaching(&d,schema,v,&|m,t|{
                let seed=m.is_some_and(|a|!a.whens.is_empty())||t.is_some_and(|a|!a.whens.is_empty());
                let i=m.map_or(0,|a|1+v.iter().position(|w|std::ptr::eq(w,a)).unwrap() as u32);
                let j=t.map_or(0,|a|1+d.tokens.iter().position(|w|std::ptr::eq(w,a)).unwrap() as u32);
                calls.borrow_mut().push((i,j,seed));seed
            });
            let calls=calls.into_inner();
            u(&mut x,calls.len() as u32);
            for (i,j,b) in calls{u(&mut x,i);u(&mut x,j);x.push(b as u8)}
            let mut want=vec![];
            for name in d.tokens.iter().map(|t|t.name.value.as_str()).chain(["-exact-Label","-exact-label","-exact-LABEL","accent","ACCENT","new","not.root","-exact-eDGe","unknown","size.x","","a","b","loop"]){
                string(&mut x,name);want.push(found.contains(name) as u8)
            }
            row(24,&xwire::packet(&d,&Vocab::default(),v,&[],&[],&[]),&x,&want)
        }
    }
}
