fn decisions(){
    for text in ["17.0","17.0.1","26","0","0.0.0","+1.02","4294967295","4294967296","-1","1.","1.2.3.4","1..3","1.2.a","", "+","17.+1.2","17.0-simulator"] {
        let v=super::frameworks::oracle_version(text);
        let mut dst=vec![];
        if let Ok(version)=v {
            for x in version {dst.extend(x.to_le_bytes());}
        }
        emit("version",0,text.as_bytes(),&dst);
    }
    let app=tempfile::tempdir().unwrap();
    for providers in [false,true]{
        let mut plan=contract::compile("component App:\n  view:\n    text \"Hello\"\n").unwrap();
        let root=app.path();
        std::fs::write(root.join("app.json"),r#"{"app":{"id":"dev.exact.providers"},"packages":["local/first"]}"#).unwrap();
        if providers {
            plan.add_view("local-s5-first-map-view",("local/first","local/first"),false,&[],"");
            let dir=root.join("modules/first");
            std::fs::create_dir_all(dir.join("ios")).unwrap();
            std::fs::write(dir.join("module.contract"),"module:\n  view map-view:\n    prop city: string\n").unwrap();
            std::fs::write(dir.join("ios/Provider.swift"),"").unwrap();
        }
        let mut s=Vec::new();
        for v in &plan.views {field(&mut s,plan.str(v.package));}
        emit("has_local",0,&s,&[super::local::has_views(&plan) as u8]);
        for m in 0..4u8 {
            let res=super::select(&plan,root,m&1!=0,m&2!=0);
            let msg=res.err().unwrap_or_default();
            emit("select",m+4*providers as u8,&[],msg.as_bytes());
        }
    }
    for i in 0..16 {
        let a=super::local::oracle_flags(i);
        emit("flags",i,&[],&a);
    }
}
fn nested(mut schema:exact_module_schema::ModuleSchema){
    use exact_module_schema::{ShapeDecl,TypeRef::*};
    let bytes=Bytes{max_bytes:None};
    let list=|ty| List{item:Box::new(ty),max_len:None};
    let mut field=schema.views[0].props[0].clone();
    field.ty=Option{inner:Box::new(list(bytes.clone()))};
    field.name="payload".into();
    field.optional=true;
    schema.shapes.push(ShapeDecl{name:"Envelope".into(),fields:vec![field.clone()],doc:Default::default()});
    let envelope=list(Named{name:"Envelope".into()});
    schema.views[0].props.push(field.clone());
    field.name="entries".into();
    field.ty=envelope.clone();
    schema.views[0].props.push(field.clone());
    schema.views[0].commands[0].args.push(field.clone());
    schema.views[0].events[0].payload=Unit;
    schema.operations[0].args.push(field);
    schema.operations[0].requires_user_activation=true;
    schema.operations[0].result=list(bytes);
    for i in 0..2{
        let bytes=super::schema::schema_bytes(&schema,"LocalFirst","First");
        let mut v=std::string::String::new();
        if i==0{
            super::views::emit(&schema,"LocalFirst","First",&mut v);
            emit("views",0,&bytes,v.as_bytes());
            v.clear();
        }
        calls::adapter(&schema,"LocalFirst","First",&mut v);
        emit("adapter",0,&bytes,v.as_bytes());
        schema.operations[0].result=Unit;
    }
}

// Both writers reach the depth stop through an optional self edge.
fn recursive(mut schema:exact_module_schema::ModuleSchema){
    use exact_module_schema::{ShapeDecl,TypeRef::*};
    let mut x=schema.views[0].props[0].clone();
    x.name="x".into();
    x.ty=Bytes{max_bytes:None};
    let mut a=x.clone();
    a.name="a".into();
    a.ty=Option{inner:Box::new(Named{name:"A".into()})};
    a.optional=true;
    schema.shapes=vec![ShapeDecl{name:"A".into(),fields:vec![x.clone(),a],doc:Default::default()}];
    x.name="f".into();
    x.ty=Named{name:"A".into()};
    schema.operations[0].args=vec![x.clone()];
    schema.views[0].props=vec![x.clone()];
    schema.views[0].commands[0].args=vec![x];
    let bytes=super::schema::schema_bytes(&schema,"LocalFirst","First");
    let mut v=std::string::String::new();
    calls::adapter(&schema,"LocalFirst","First",&mut v);
    assert!(v.contains(r#".record(["f": .record(["x": .bytes])])"#),"{v}");
    emit("adapter",0,&bytes,v.as_bytes());
    v.clear();
    super::views::emit(&schema,"LocalFirst","First",&mut v);
    emit("views",0,&bytes,v.as_bytes());
}
